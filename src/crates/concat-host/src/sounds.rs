// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The user's own sound board: the Audio page's own shelf.
//!
//! The board is a folder (by default `<library>/audio/`, see
//! [`AppDirs::library`]; or one the person chose), and the folder is the
//! truth: every sound file in it is on the board, and a folder inside it is a
//! category - the first folder of a sound's path - so a person makes a
//! category by making a folder, and none is there until they do. A sound
//! brought in is copied into it, so it is there in every project and survives
//! the original being moved or deleted. Beside the files is `library.json`,
//! a cache: each sound's name, its file, how long it is and a small
//! envelope of it - sixty-four bars, read once - so the shelf draws every
//! card without decoding anything when it opens. A file the cache does not
//! know yet (put there in the Finder) is listed at once and read on a
//! worker; see [`Library::pending`].
//!
//! Beside them, Concat's own sounds: a manifest read from the assets
//! repository when the shelf is first asked for, and each sound fetched
//! on first use into `<data>/sounds/`, checked against its digest; see
//! `docs/AUDIO_LIBRARY.md`.
//!
//! Nothing here touches a project. A sound put on the timeline is copied
//! again into that project's own folder by the window, so a project never
//! points into the library and removing a sound from it breaks nothing.

use std::path::{Path, PathBuf};

use concat_core::Halt;
use serde::{Deserialize, Serialize};

use crate::AppDirs;

/// How many bars a card's envelope has.
pub const BARS: usize = 64;

/// The extensions the library takes: sound files, the way the bin's
/// import names them. A video's soundtrack is not a library sound.
pub const EXTENSIONS: [&str; 9] = [
    "mp3", "wav", "aac", "m4a", "flac", "ogg", "opus", "aif", "aiff",
];

/// One sound in the library.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sound {
    /// Stable for as long as the sound is in the library; what a drag
    /// carries and what the index is keyed by.
    pub id: String,
    /// What the card says: the file's name without its extension, at
    /// first.
    pub name: String,
    /// The file's path inside the board's folder, `/` between folders:
    /// `Whoosh/air.wav`, or `air.wav` for one in no folder.
    pub file: String,
    /// Seconds.
    pub duration: f64,
    /// The first folder of its path; empty for a sound in none. Worked out
    /// from the path every time the board is read, never trusted from the
    /// cache.
    #[serde(default)]
    pub category: String,
    /// The envelope: [`BARS`] peaks, each `0..=1`, quantised to hundredths.
    #[serde(default)]
    pub bars: Vec<f32>,
    /// When it came in, as Unix seconds: the shelf's order, newest first.
    #[serde(default)]
    pub added: u64,
}

/// The index on disk.
#[derive(Serialize, Deserialize, Default)]
struct Index {
    #[serde(default)]
    sounds: Vec<Sound>,
}

/// The library: its folder and what is in it.
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// The folder: the copies and the index beside them.
    pub dir: PathBuf,
    /// Newest first.
    pub sounds: Vec<Sound>,
}

impl Library {
    /// Where the library lives on this machine.
    pub fn dir_in(dirs: &AppDirs) -> PathBuf {
        dirs.library().join("audio")
    }

    /// The library as the index has it. A missing or unreadable index is
    /// an empty library, and a sound whose copy has gone is left out.
    pub fn open(dirs: &AppDirs) -> Library {
        Library::at(Self::dir_in(dirs))
    }

    /// The library in `dir`; see [`Library::open`]. The folder is read for
    /// its sound files; the cache lends what it knows of each, newest first.
    pub fn at(dir: PathBuf) -> Library {
        let index: Index = std::fs::read(dir.join("library.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut known: std::collections::HashMap<String, Sound> = index
            .sounds
            .into_iter()
            .filter(|sound| is_safe_path(&sound.file))
            .map(|sound| (sound.file.clone(), sound))
            .collect();
        let mut sounds: Vec<Sound> = scan(&dir)
            .into_iter()
            .map(|file| {
                let mut sound = known.remove(&file).unwrap_or_else(|| unlisted(&dir, &file));
                sound.category = category_of(&file);
                sound
            })
            .collect();
        newest_first(&mut sounds);
        Library { dir, sounds }
    }

    /// The files on the board the cache knows nothing of: listed, but not
    /// yet read for their length and envelope.
    pub fn pending(&self) -> Vec<String> {
        self.sounds
            .iter()
            .filter(|sound| sound.duration <= 0.0 && sound.bars.is_empty())
            .map(|sound| sound.file.clone())
            .collect()
    }

    /// The categories there are: the folders with a sound in them, by name.
    /// A folder with nothing in it is not one.
    pub fn folders(&self) -> Vec<String> {
        let mut folders: Vec<String> = self
            .sounds
            .iter()
            .filter(|sound| !sound.category.is_empty())
            .map(|sound| sound.category.clone())
            .collect();
        folders.sort_by_key(|name| name.to_lowercase());
        folders.dedup();
        folders
    }

    /// The copy of `sound` on disk.
    pub fn path_of(&self, sound: &Sound) -> PathBuf {
        self.dir.join(&sound.file)
    }

    /// The sound by its id.
    pub fn get(&self, id: &str) -> Option<&Sound> {
        self.sounds.iter().find(|sound| sound.id == id)
    }

    /// Writes the index, through a temporary file and a rename, so a crash
    /// mid-write leaves the last one whole.
    fn save(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir)
            .map_err(|error| format!("could not create {}: {error}", self.dir.display()))?;
        let index = Index {
            sounds: self.sounds.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&index).map_err(|error| error.to_string())?;
        let path = self.dir.join("library.json");
        let partial = self.dir.join("library.json.partial");
        std::fs::write(&partial, bytes)
            .and_then(|()| std::fs::rename(&partial, &path))
            .map_err(|error| format!("could not write {}: {error}", path.display()))
    }

    /// Takes in a sound [`prepare`] made, and writes the index.
    pub fn add(&mut self, mut sound: Sound) -> Result<(), String> {
        sound.category = category_of(&sound.file);
        self.sounds.retain(|held| held.id != sound.id);
        self.sounds.insert(0, sound);
        newest_first(&mut self.sounds);
        self.save()
    }

    /// [`Library::add`] for several, writing the cache once.
    pub fn add_many(&mut self, sounds: Vec<Sound>) -> Result<(), String> {
        for mut sound in sounds {
            sound.category = category_of(&sound.file);
            self.sounds.retain(|held| held.id != sound.id);
            self.sounds.push(sound);
        }
        newest_first(&mut self.sounds);
        self.save()
    }

    /// Copies the board - or the sounds of one folder of it - into `dest`,
    /// folders and all, and marks `dest` as a board so that importing it
    /// again puts each folder back where it was. A file already there of the
    /// same size is left. Returns how many were copied.
    pub fn export(&self, category: Option<&str>, dest: &Path) -> Result<usize, String> {
        let mut copied = 0;
        for sound in &self.sounds {
            if category.is_some_and(|wanted| !sound.category.eq_ignore_ascii_case(wanted)) {
                continue;
            }
            let from = self.path_of(sound);
            let to = dest.join(&sound.file);
            if let (Ok(a), Ok(b)) = (std::fs::metadata(&from), std::fs::metadata(&to))
                && a.len() == b.len()
            {
                continue;
            }
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
            }
            std::fs::copy(&from, &to)
                .map_err(|error| format!("could not copy {}: {error}", from.display()))?;
            copied += 1;
        }
        std::fs::create_dir_all(dest)
            .and_then(|()| std::fs::write(dest.join(BOARD_MARK), b""))
            .map_err(|error| format!("could not write in {}: {error}", dest.display()))?;
        Ok(copied)
    }

    /// Deletes the copy and forgets the sound. A copy already gone is not
    /// an error: what the person asked for is that it be gone.
    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let Some(at) = self.sounds.iter().position(|sound| sound.id == id) else {
            return Ok(());
        };
        let sound = self.sounds.remove(at);
        let path = self.path_of(&sound);
        if let Err(error) = std::fs::remove_file(&path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            self.sounds.insert(at, sound);
            return Err(format!("could not delete {}: {error}", path.display()));
        }
        self.save()
    }
}

/// Whether a path is a sound the library takes, by its extension.
pub fn is_sound(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// The file that says a folder was written by [`Library::export`].
pub const BOARD_MARK: &str = ".lynxsounds";

/// How deep a folder is read for sounds: enough for `Whoosh/Air/x.wav` and
/// a little more, not so deep that a stray drive is walked.
const DEPTH: usize = 4;

/// The first folder of a board path, or nothing for a file in none.
pub fn category_of(file: &str) -> String {
    file.split_once('/')
        .map(|(folder, _)| folder.to_owned())
        .unwrap_or_default()
}

/// A path under the board with nothing in it that could walk out of the
/// folder: no leading slash, no `..`, no drive, no empty part.
pub fn is_safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Every sound file under `root`, as board paths. Names beginning with a dot
/// are the system's or ours and are passed over, so is the cache.
pub fn scan(root: &Path) -> Vec<String> {
    fn walk(root: &Path, at: &Path, depth: usize, found: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(at) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.starts_with("library.json") {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                if depth < DEPTH {
                    walk(root, &path, depth + 1, found);
                }
            } else if is_sound(&path)
                && let Ok(relative) = path.strip_prefix(root)
            {
                let parts: Vec<String> = relative
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect();
                found.push(parts.join("/"));
            }
        }
    }
    let mut found = Vec::new();
    walk(root, root, 0, &mut found);
    found.sort();
    found
}

/// The id a board path has: the same every time the board is read.
fn id_of(file: &str) -> String {
    format!(
        "{:012x}",
        crate::media::fnv1a(file.as_bytes()) & 0xffff_ffff_ffff
    )
}

/// A sound found on the board that nothing is known of yet: named and
/// dated from its file, its length and envelope left for [`analyse`].
fn unlisted(dir: &Path, file: &str) -> Sound {
    let modified = std::fs::metadata(dir.join(file))
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());
    Sound {
        id: id_of(file),
        name: Path::new(file)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| file.to_owned()),
        file: file.to_owned(),
        duration: 0.0,
        category: category_of(file),
        bars: Vec::new(),
        added: modified,
    }
}

/// Newest first, and by name among those of a second.
fn newest_first(sounds: &mut [Sound]) {
    sounds.sort_by(|a, b| {
        b.added
            .cmp(&a.added)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// Reads a file already on the board for what its card needs. Slow - a
/// decode of the whole file - so a worker's.
pub fn analyse(dir: &Path, file: &str) -> Result<Sound, String> {
    if !is_safe_path(file) {
        return Err(format!("{file} is not a place on the board"));
    }
    let path = dir.join(file);
    let summary = crate::media::probe(&path.to_string_lossy())?;
    if summary.audio.is_none() {
        return Err(format!("{} has no sound in it", path.display()));
    }
    let duration = summary.duration.unwrap_or(0.0).max(0.01);
    let mut sound = unlisted(dir, file);
    sound.duration = duration;
    sound.bars = envelope(&path, duration).unwrap_or_default();
    Ok(sound)
}

/// [`analyse`], and for a file that cannot be read a sound of no length,
/// so the board lists it - the person can see it and take it out - and does
/// not try it again every time the page opens.
pub fn read_or_stub(dir: &Path, file: &str) -> Sound {
    analyse(dir, file).unwrap_or_else(|_| {
        let mut sound = unlisted(dir, file);
        sound.duration = 0.01;
        sound
    })
}

/// Copies one sound of a folder being imported onto the board at `target`
/// (a board path), reading it for its card. `Ok(None)` when a file of that
/// name and size is already there, which is left as it is.
pub fn import_one(dir: &Path, source: &Path, target: &str) -> Result<Option<Sound>, String> {
    if !is_safe_path(target) || !is_sound(source) {
        return Err(format!("{} is not a sound file", source.display()));
    }
    let size = std::fs::metadata(source)
        .map_err(|error| format!("{}: {error}", source.display()))?
        .len();
    let mut file = target.to_owned();
    if let Ok(held) = std::fs::metadata(dir.join(&file)) {
        if held.len() == size {
            return Ok(None);
        }
        // Another sound of the same name: this one takes a number.
        let (folder, name) = file.rsplit_once('/').unwrap_or(("", file.as_str()));
        let stem = Path::new(name)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let extension = Path::new(name)
            .extension()
            .map(|extension| extension.to_string_lossy().into_owned())
            .unwrap_or_default();
        let at = dir.join(folder);
        let numbered = free_name(&at, &stem, &extension);
        file = if folder.is_empty() {
            numbered
        } else {
            format!("{folder}/{numbered}")
        };
    }
    let to = dir.join(&file);
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }
    std::fs::copy(source, &to)
        .map_err(|error| format!("could not copy {}: {error}", source.display()))?;
    analyse(dir, &file).map(Some)
}

/// The sounds of a folder the person picked to bring in, each with the board
/// path it should land on. A folder written by [`Library::export`] goes back
/// as it was; any other folder becomes a category of its own name.
pub fn plan_folder(source: &Path) -> Vec<(PathBuf, String)> {
    let kept = source.join(BOARD_MARK).is_file();
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    scan(source)
        .into_iter()
        .map(|relative| {
            let target = if kept || name.is_empty() {
                relative.clone()
            } else {
                format!("{}/{relative}", clean_component(&name))
            };
            (source.join(&relative), target)
        })
        .collect()
}

/// A folder or file name with what a file system will not take replaced.
fn clean_component(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_matches('.').to_owned();
    if clean.is_empty() {
        "Sounds".to_owned()
    } else {
        clean
    }
}

/// A file name with nothing in it that could walk out of a folder.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && Path::new(name).file_name().is_some_and(|file| file == name)
}

/// Copies `source` into the library folder `dir` and reads what its card
/// needs: how long it is, and its envelope. Slow - a decode of the whole
/// file - so a worker's; [`Library::add`] then takes the result in on the
/// window's thread.
///
/// The copy keeps the file's own name, numbered when the folder already
/// has one by it, and a file that is not sound is refused before anything
/// is copied.
pub fn prepare(dir: &Path, source: &Path) -> Result<Sound, String> {
    prepare_in(dir, "", source)
}

/// [`prepare`], into the folder `category` of the board; none for the
/// board's own. The folder is made when it is not there.
pub fn prepare_in(dir: &Path, category: &str, source: &Path) -> Result<Sound, String> {
    if !is_sound(source) {
        return Err(format!("{} is not a sound file", source.display()));
    }
    let summary = crate::media::probe(&source.to_string_lossy())?;
    if summary.audio.is_none() {
        return Err(format!("{} has no sound in it", source.display()));
    }
    let folder = if category.is_empty() {
        dir.to_path_buf()
    } else {
        dir.join(clean_component(category))
    };
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not create {}: {error}", folder.display()))?;
    let stem = source
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Sound".to_owned());
    let extension = source
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let name = free_name(&folder, &stem, &extension);
    let target = folder.join(&name);
    std::fs::copy(source, &target)
        .map_err(|error| format!("could not copy {}: {error}", source.display()))?;
    let file = if category.is_empty() {
        name
    } else {
        format!("{}/{name}", clean_component(category))
    };
    let duration = summary.duration.unwrap_or(0.0).max(0.01);
    let bars = envelope(&target, duration).unwrap_or_default();
    let mut sound = unlisted(dir, &file);
    sound.name = stem;
    sound.duration = duration;
    sound.bars = bars;
    sound.added = now();
    Ok(sound)
}

/// `stem.extension` in `dir`, or `stem 2.extension` and on, whichever is
/// free, with anything that could not be a plain file name taken out.
fn free_name(dir: &Path, stem: &str, extension: &str) -> String {
    let clean: String = stem
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_matches('.');
    let clean = if clean.is_empty() { "Sound" } else { clean };
    let named = |n: u32| {
        let stem = if n == 1 {
            clean.to_owned()
        } else {
            format!("{clean} {n}")
        };
        if extension.is_empty() {
            stem
        } else {
            format!("{stem}.{extension}")
        }
    };
    (1..)
        .map(named)
        .find(|name| name != "library.json" && !dir.join(name).exists())
        .unwrap_or_else(|| "Sound".to_owned())
}

/// The envelope a card draws: [`BARS`] peaks across the whole file.
pub fn envelope(path: &Path, duration: f64) -> Option<Vec<f32>> {
    // A hundred buckets a second is plenty for sixty-four bars, and a
    // tenth of the work of the timeline's resolution.
    let peaks = concat_media::peaks::extract(path, 100, None).ok()?;
    let span = if duration > 0.0 {
        duration as f32
    } else {
        peaks.len() as f32 / peaks.buckets_per_second.max(1.0)
    };
    if span <= 0.0 {
        return None;
    }
    let pitch = span / BARS as f32;
    Some(
        (0..BARS)
            .map(|bar| {
                let (low, high) = peaks.extremes(bar as f32 * pitch, (bar + 1) as f32 * pitch);
                (high.max(-low).clamp(0.0, 1.0) * 100.0).round() / 100.0
            })
            .collect(),
    )
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

// ── Concat's own sounds ─────────────────────────────────────────────────

/// The Concat shelf's manifest, as `concatapp/assets/audio/manifest.json`
/// has it; the schema is `docs/AUDIO_LIBRARY.md`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Catalogue {
    /// The format: 1.
    #[serde(default)]
    pub version: u32,
    /// The sounds, in the order the shelf shows them.
    #[serde(default)]
    pub sounds: Vec<Listed>,
}

/// One sound of Concat's.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Listed {
    /// Stable for ever: `[a-z0-9-]`.
    pub id: String,
    /// What the row shows.
    pub name: String,
    /// Whoosh, Impact, Riser, Ambience or Music.
    #[serde(default)]
    pub category: String,
    /// The file's name in the repository's `audio/` folder.
    pub file: String,
    /// Seconds.
    #[serde(default)]
    pub duration: f64,
    /// Its size, for the progress bar; 0 when not given.
    #[serde(default)]
    pub bytes: u64,
    /// CC0-1.0, and nothing else is shown.
    #[serde(default)]
    pub license: String,
    /// Where it was found.
    #[serde(default)]
    pub source: String,
    /// Who made it, when known.
    #[serde(default)]
    pub author: String,
    /// Lowercase hex: what the download must match.
    #[serde(default)]
    pub sha256: String,
}

impl Listed {
    /// Whether the entry can be offered: a plain file name, an id of the
    /// shape the cache keys on, a digest to check against, and CC0.
    pub fn is_offered(&self) -> bool {
        let license = self.license.to_ascii_uppercase();
        !self.id.is_empty()
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && is_plain_name(&self.file)
            && self.sha256.len() == 64
            && self.sha256.chars().all(|c| c.is_ascii_hexdigit())
            && (license == "CC0" || license == "CC0-1.0")
    }
}

impl Catalogue {
    /// Read from the manifest's bytes, keeping only the entries that can be
    /// offered.
    pub fn parse(bytes: &[u8]) -> Result<Catalogue, String> {
        let mut catalogue: Catalogue = serde_json::from_slice(bytes)
            .map_err(|error| format!("the sound list is not readable: {error}"))?;
        catalogue.sounds.retain(Listed::is_offered);
        for sound in &mut catalogue.sounds {
            sound.sha256.make_ascii_lowercase();
        }
        Ok(catalogue)
    }

    /// The sound by its id.
    pub fn get(&self, id: &str) -> Option<&Listed> {
        self.sounds.iter().find(|sound| sound.id == id)
    }
}

/// Where Concat's sounds and their manifest are cached: `<data>/sounds/`.
pub fn cache_dir(dirs: &AppDirs) -> PathBuf {
    dirs.data.join("sounds")
}

/// The manifest as last fetched, when it has been.
pub fn cached_catalogue(dirs: &AppDirs) -> Option<Catalogue> {
    let bytes = std::fs::read(cache_dir(dirs).join("manifest.json")).ok()?;
    Catalogue::parse(&bytes).ok()
}

/// Fetches the manifest, and keeps it for the sessions after. `Ok(None)`
/// when there is none yet - the repository answers 404 until the pack is
/// published - which the shelf says as "coming soon" rather than as an
/// error.
pub fn fetch_catalogue(dirs: &AppDirs) -> Result<Option<Catalogue>, String> {
    use std::io::Read;
    let response = match crate::net::get(
        crate::models::SOUNDS_MANIFEST,
        std::time::Duration::from_secs(15),
        std::time::Duration::from_secs(30),
        crate::net::Trust::Shipped,
        &|request| request,
    ) {
        Ok(response) => response,
        Err(failure) if matches!(failure.error, ureq::Error::Status(404, _)) => return Ok(None),
        Err(failure) => {
            return Err(format!(
                "the sound list did not answer: {}: {failure}",
                failure.cause.describe()
            ));
        }
    };
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(4 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("the sound list did not arrive: {error}"))?;
    let catalogue = Catalogue::parse(&bytes)?;
    let dir = cache_dir(dirs);
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(dir.join("manifest.json"), &bytes);
    }
    Ok(Some(catalogue))
}

/// Where `sound` is kept once downloaded: its digest's head in the name,
/// so new bytes under the same name are a new file.
pub fn cached_file(dirs: &AppDirs, sound: &Listed) -> PathBuf {
    cache_dir(dirs).join(format!("{}-{}", &sound.sha256[..12], sound.file))
}

/// Downloads `sound` into the cache from the mirror, then the repository,
/// and checks it against its digest; a file that does not match is
/// deleted. Returns where it is. Blocks: a worker's.
pub fn fetch_sound(
    dirs: &AppDirs,
    sound: &Listed,
    cancel: &std::sync::atomic::AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, Halt> {
    let target = cached_file(dirs, sound);
    if target.is_file() {
        return Ok(target);
    }
    let dir = cache_dir(dirs);
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("could not create {}: {error}", dir.display()))?;
    let partial = target.with_extension("partial");
    let mut last = String::new();
    for url in crate::models::sound_sources(&sound.file) {
        match crate::models::download(&url, &partial, sound.bytes, cancel, progress) {
            Ok(_) => match crate::models::verify(&partial, &sound.sha256) {
                Ok(()) => {
                    std::fs::rename(&partial, &target)
                        .map_err(|error| format!("could not keep {}: {error}", target.display()))?;
                    return Ok(target);
                }
                Err(error) => {
                    let _ = std::fs::remove_file(&partial);
                    last = error;
                }
            },
            Err(Halt::Cancelled) => return Err(Halt::Cancelled),
            Err(Halt::Failed(error)) => last = error,
        }
    }
    Err(Halt::Failed(last))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("concat-sounds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_name_is_numbered_rather_than_overwritten() {
        let dir = scratch("names");
        assert_eq!(free_name(&dir, "Whoosh", "wav"), "Whoosh.wav");
        std::fs::write(dir.join("Whoosh.wav"), b"x").unwrap();
        assert_eq!(free_name(&dir, "Whoosh", "wav"), "Whoosh 2.wav");
        assert_eq!(free_name(&dir, "../up", "wav"), "_up.wav");
        assert_eq!(free_name(&dir, "  ", "mp3"), "Sound.mp3");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_sound_files_are_taken() {
        assert!(is_sound(Path::new("/a/Rain.WAV")));
        assert!(is_sound(Path::new("b.m4a")));
        assert!(!is_sound(Path::new("clip.mp4")));
        assert!(!is_sound(Path::new("noextension")));
    }

    /// The index keeps what is added, newest first, survives a reopen, and
    /// forgets a sound whose copy has gone; a removal deletes the copy.
    #[test]
    fn the_index_round_trips_and_a_removal_deletes_the_copy() {
        let dir = scratch("index");
        let mut library = Library::at(dir.clone());
        assert!(library.sounds.is_empty());
        for (id, file) in [("a", "One.wav"), ("b", "Two.wav")] {
            std::fs::write(dir.join(file), b"riff").unwrap();
            library
                .add(Sound {
                    id: id.into(),
                    name: file.trim_end_matches(".wav").into(),
                    file: file.into(),
                    duration: 1.5,
                    category: String::new(),
                    bars: vec![0.5; BARS],
                    added: 1,
                })
                .unwrap();
        }
        let reopened = Library::at(dir.clone());
        assert_eq!(
            reopened
                .sounds
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            ["b", "a"]
        );
        assert_eq!(reopened.get("a").unwrap().bars.len(), BARS);

        library.remove("b").unwrap();
        assert!(!dir.join("Two.wav").exists());
        std::fs::remove_file(dir.join("One.wav")).unwrap();
        assert!(
            Library::at(dir.clone()).sounds.is_empty(),
            "a missing copy is left out"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Only CC0 entries with a digest and a plain file name are offered.
    #[test]
    fn a_manifest_offers_only_what_it_can_check() {
        let digest = "A".repeat(64);
        let bytes = format!(
            r#"{{"version":1,"sounds":[
                {{"id":"whoosh-1","name":"Whoosh","category":"Whoosh","file":"w.ogg","duration":1.2,"license":"CC0-1.0","source":"s","sha256":"{digest}"}},
                {{"id":"bad","name":"No digest","file":"x.ogg","license":"CC0"}},
                {{"id":"paid","name":"Not CC0","file":"y.ogg","license":"CC-BY-4.0","sha256":"{digest}"}},
                {{"id":"up","name":"Escapes","file":"../z.ogg","license":"CC0","sha256":"{digest}"}}
            ]}}"#
        );
        let catalogue = Catalogue::parse(bytes.as_bytes()).expect("parses");
        assert_eq!(catalogue.sounds.len(), 1);
        let sound = catalogue.get("whoosh-1").unwrap();
        assert_eq!(sound.sha256, "a".repeat(64), "digests compare in lowercase");
        let dirs = AppDirs::under(Path::new("/cache"));
        assert_eq!(
            cached_file(&dirs, sound),
            Path::new("/cache/sounds/aaaaaaaaaaaa-w.ogg")
        );
        assert!(Catalogue::parse(b"not json").is_err());
    }

    /// An index that names a file outside the folder is not believed.
    #[test]
    fn an_index_cannot_point_out_of_the_folder() {
        let dir = scratch("escape");
        std::fs::write(
            dir.join("library.json"),
            br#"{"sounds":[{"id":"x","name":"x","file":"../x.wav","duration":1}]}"#,
        )
        .unwrap();
        assert!(Library::at(dir.clone()).sounds.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

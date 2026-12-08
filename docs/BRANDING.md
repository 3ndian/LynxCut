# The app's name

The name people see is in **one file**: `src/crates/concat/brand.txt`. Change
that file (no trailing newline needed; it is trimmed) and rebuild:

- the window title and About;
- every message in every language: the locale files write the name as
  `{app}` and the app fills it in;
- the Windows file properties (product name and description), through
  `build.rs`;
- anything new written in Rust should use `crate::brand::name()`, not the
  word itself.

## What the file does not reach

These carry the name too and are changed by hand when the name changes:

| Where | What |
| --- | --- |
| `assets/linux/nfpm.yaml`, `.github/workflows/build-app.yml` | package names, `Concat-*` file names, the desktop entry |
| macOS bundle (`Info.plist`, bundle id) and Windows installer | the name macOS and the installer show |
| `assets/icons`, `generate-icons.sh` | icon files named `concat.*` |
| the app id `app.concat.editor` and the `.concat` project extension | data folders and project files; changing them makes the new app unable to find the old one's settings and projects, so they are kept on purpose |
| `README.md`, `LICENSING.md`, `TRADEMARK.md` and friends | prose and the credit to Concat, which stays |
| source file headers (`SPDX-FileCopyrightText`) | names of copyright holders, not of the app |
| `ui/dialogs/settings.slint`, the key set called "LynxCut", and `keymap.rs` | the key set's name is also how a chosen key set is remembered |
| log lines in Rust that say "Concat" | only read by whoever reads a log |

The credit to Concat (the project this was forked from) is meant to stay
whatever the app is called.

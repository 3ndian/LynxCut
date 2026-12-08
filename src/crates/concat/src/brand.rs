// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! The app's name, in one place. It is the text of `brand.txt` beside this
//! crate's `Cargo.toml`: change that one file and the window title, About,
//! every message ("{app}" in the locale files) and the Windows file
//! properties follow. See `docs/BRANDING.md` for what it does not reach.

/// The raw text of `brand.txt`.
const RAW: &str = include_str!("../brand.txt");

/// The app's name as people see it.
pub fn name() -> &'static str {
    RAW.trim()
}

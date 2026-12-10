# TermiNote

Write and organize notes on Windows 11. Notes stay on your computer.

**On this page:** [Start here](#start-here) · [Screenshots](#screenshots) · [Guide](#help-and-reference)

## Start here

Choose the Windows x64 installer or portable ZIP. Create a note, add a tag, or search notes.

[Downloads](https://github.com/SeanShaffer88/TermiNote/releases)

TermiNote is a Windows 11 x64 desktop notes app with a dark terminal-style theme. The app and shared note logic are written in Rust, with a Rust-authored Dioxus interface hosted by Tauri.

## Install

Use Windows 11 x64. Download either asset from the [latest release](https://github.com/SeanShaffer88/TermiNote/releases/latest):

- `TermiNote-Setup-x64.exe` - per-user installer.
- `TermiNote-Portable-x64.zip` - unzip and run `TermiNote.exe`; `portable.txt` keeps data beside the program.

The installer is currently unsigned, so Windows SmartScreen may ask for confirmation.

## Screenshots

![Theme picker in TermiNote, with Terminal Green selected](docs/screenshots/terminote-0.9.1-theme-picker.png)

Captured from TermiNote 0.9.1 on Windows. This is the first-launch theme picker, with no personal notes open.

## Help and reference

<details>
<summary>Usage and troubleshooting</summary>

## What it does

- Shows compact notes with title, preview, tags, and changed date.
- Expands notes inline: edit title, tags, Markdown text, or checklist items without switching screens. Changes save automatically.
- Suggests existing tags while typing; search and tag filters include note contents.
- Hides scrollbar chrome but keeps lists and editors scrollable; the text-size setting scales all app text.
- Lets you choose from 14 built-in themes in Settings with live preview, or at the once-only first-launch prompt. Custom themes can be exported to and imported from JSON files in Settings.
- Keeps the three-dot menu at the top with Recycle Bin, Command palette, Keyboard shortcuts, and Delete All Notes.
- Offers Markdown edit, split, and preview modes, formatting tools, find/replace, and list conversion.
- Supports pinning, manual reorder, Trash, recovery drafts, JSON import/export, and full data-folder backup/restore.
- Understands search operators in the search box: `tag:`, `title:`, `is:pinned`, `is:tagged`, and `"quoted phrases"`, combined with plain terms; results are ranked by relevance.
- Opens a command palette with Ctrl+K for fast actions and note jumping, and lists all shortcuts in a dialog.
- Supports note templates: define reusable templates in Settings and pick one when creating a note from the add button.
- Renders `[[wiki links]]` between notes, shows backlinks under the editor, and highlights code blocks for common languages.
- Exports the active note as HTML and prints it via the editor toolbar.
- Purges Trash items automatically after a configurable retention period and takes scheduled automatic backups (with pruning) into the data folder's `backups/auto` directory.
- Shows a What's New dialog after updates summarizing the latest CHANGELOG entry.
- Registers a global Ctrl+Alt+N quick-capture hotkey that appends a Quick capture note and brings the window forward.
- Restores the previous window size, position, and maximized state. A single tray click restores a hidden or minimized window; the tray menu can create a new note, and tray Quit exits reliably after pending edits get time to flush.
- Includes a CLI using the same Rust note core.
- Keeps notes and settings local. Automatic update checks can be disabled in Settings.

The app uses the established near-black, scanline, green-text, green-accent terminal theme as its default. Fourteen built-in themes (including Minimalist, Catppuccin, Nord, Tokyo Night, Dracula, Gruvbox Dark, Everforest, Rose Pine, Kanagawa, Monokai, Solarized Dark/Light, and OLED Black) can be picked in Settings with live preview, and a once-only first-launch prompt offers the same choice; custom themes can be shared as JSON files. Rust handles the UI logic, storage, Markdown, CLI, and Windows lifecycle; no Flutter or Dart source remains.

## Data and compatibility

- Normal data folder: `%LOCALAPPDATA%\TermiNote`.
- Set `TERMINOTE_DATA` to use another data folder.
- Portable mode stores data next to the executable.
- Notes are individual `.md` files; Trash and recovery drafts remain in the same data folder.
- Existing `notes.json` data and the previous `settings.json` shape are read and migrated. JSON remains available for import/export.
- Uninstalling the app does not remove notes.

</details>

<details>
<summary>Build, tests and automation</summary>

## Build and test

Install Rust for the MSVC target, the Dioxus CLI (`dx`), the Tauri CLI (`cargo-tauri`), and Inno Setup 6. Build on Windows 11 x64:

```powershell
cargo test --locked -p terminote-core
cargo test --locked -p terminote-ui
cargo check --locked -p terminote-ui --target wasm32-unknown-unknown
Push-Location src-tauri
cargo tauri build --target x86_64-pc-windows-msvc --no-bundle
cargo test --locked -p terminote --lib
Pop-Location
ISCC.exe /DAppVersion=0.9.1 installer\TermiNote.iss
```

The release workflow publishes an Inno Setup installer and a separate portable ZIP. CI checks the core, WebAssembly UI, Windows build, updater safeguards, and packaging; the hosted Windows job installs the build and tests tray restore and Quit. See [QUALITY.md](QUALITY.md) for the verification boundary.

## CLI

Run commands from a terminal with `TermiNote.exe <command>`. Use `TermiNote.exe help` for the complete syntax. The core commands are:

```text
add, list, show, edit, search, delete, duplicate
listify, format, render, toc, export-html
pin, unpin, tag, untag, rename-tag, tags
trash, restore, delete-forever, empty-trash, delete-all
export, import, add-file, backup, restore-backup, stats
```

Destructive commands require explicit confirmation flags where appropriate.

### Use from a script or local AI

Use `terminote-cli.exe` alongside `TermiNote.exe` in new Setup and Portable builds.
When building from source, build the console-only executable with `cargo build --locked -p terminote-core --bin terminote-cli --release`.
Run `target/release/terminote-cli.exe` directly to capture output without starting the desktop app.
Use `--json` with `list`, `search`, `show`, `tags`, `trash`, or `stats`.

```powershell
$env:TERMINOTE_DATA = 'C:\path\to\your\notebook'
.\target\release\terminote-cli.exe search "meeting notes" --json
```

Give `TERMINOTE_DATA` an explicit notebook folder when using a portable notebook
or testing against a separate copy. The CLI and desktop app share a lock. If
the desktop app has the notebook open, quit it from the tray before running
commands against that notebook. Choosing a data folder lets the CLI read or
change its notes; give local AI access only to a notebook you intend to share.

## Source layout

- `crates/core` - note model, Markdown files, migration, backups, recovery, and CLI operations.
- `ui` - Rust/Dioxus interface and theme styles.
- `src-tauri` - Tauri commands, Windows tray/window lifecycle, single-instance behavior, and updater.
- `.github/workflows` - Linux/core and Windows x64 CI plus tagged releases.

TermiNote is licensed under MIT. See [LICENSE](LICENSE).

</details>

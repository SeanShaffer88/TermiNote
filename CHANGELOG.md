# Changelog

All notable changes to TermiNote are recorded here.

## 0.9.1 - 2026-12-05

- Fix the first-launch theme prompt: clicking a theme now previews it live
  (the preview-clearing effect no longer treats the prompt as a closed
  Settings panel and immediately reverts the selection).
- Hide the + Add note button while a note is open in the editor.

## 0.9.0 - 2026-12-05

- Fix silent failures when a native command returns an error: invoke rejections
  are now caught and shown in the status bar (for example when creating or
  saving a note), instead of dying quietly and freezing further actions.
- Reduce the native quit fallback from 8 seconds to 3 seconds so a stuck
  interface cannot delay exit.
- Add structured search operators: `tag:`, `title:`, `is:pinned`, `is:tagged`,
  and quoted exact phrases, with relevance-ranked results (title hits above tag
  and body hits, pinned notes boosted).
- Add a command palette on Ctrl+K for jumping to notes and running actions.
- Add note templates: define reusable Markdown starters in Settings; the Add
  note action offers them when any exist.
- Add wiki links: `[[note title]]` renders in preview and exports, and expanded
  notes show a Linked-from backlinks panel.
- Add per-note actions: export the open note as HTML to a file path, and print
  it (or save it as PDF from the print dialog).
- Add code syntax highlighting for fenced blocks (Rust, JavaScript/TypeScript,
  Python, shell, JSON) using theme variables; Markdown tables already render.
- Add a Trash auto-purge setting (off by default): trashed notes older than the
  configured number of days are removed at startup.
- Add scheduled automatic backups (off by default): at startup, back up the
  data folder to `backups/auto` every N days, keeping the last N backups.
- Add a What's New dialog: after an update, the matching CHANGELOG section is
  shown once per version.
- Add a keyboard-shortcuts reference in the three-dot menu.
- Add custom theme import/export as JSON files, applied as inline variable
  overrides with the 16 shared theme properties.
- Add a global quick-capture hotkey (Ctrl+Alt+N): creates a Quick capture note
  from anywhere and restores the window.

## 0.8.8 - 2026-12-05

- Add a theme system: a Settings theme picker with live preview and a once-only
  first-launch prompt offering the same choice with Skip.
- Add 14 built-in themes: Terminal Green (default), Minimalist, Catppuccin,
  Nord, Tokyo Night, Dracula, Gruvbox Dark, Everforest, Rose Pine, Kanagawa,
  Monokai, Solarized Dark, Solarized Light, and OLED Black. Unknown or missing
  theme values fall back to Terminal Green.

## 0.8.7 - 2026-12-05

- Apply an explicit Content Security Policy to the packaged app and align the
  Tauri config version with the workspace release.
- New terminal-green theme: green text and green accent on the near-black
  scanline background across the app, settings, and exported HTML.
- Keep TermiNote open when unsaved edits cannot be preserved during Quit, update, or backup restore.
- Report invalid settings and failed update checks instead of silently treating them as success.
- Add headless tests for pending recovery-draft persistence.

## 0.8.6 - 2026-12-01

- Prevent stale autosaves from deleting newer recovery drafts.
- Make Quit work before UI listeners register and when the UI stops responding.
- Show tray note-creation failures and test creating a note on Windows.

## 0.8.5 - 2026-11-28

- Use TermiNote from the command line without opening the app. Local tools can list, search, and read notes in a format they can use.

## 0.8.4 — 2026-11-19

- Restore minimized windows with one tray click, and make tray Quit exit reliably after pending edits get time to flush.
- Add hosted Windows coverage for tray restore, Quit, installer, and portable x64 packaging.

## 0.8.3 — 2026-11-18

- Hide scrollbars while keeping the lists and editors scrollable.
- Keep the three-dot menu at the top of the window with only Recycle Bin and Delete All Notes.
- Apply the text-size setting to all app text.
- Make tray Quit exit after pending edits are flushed, without reopening the window.

## 0.8.2 — 2026-11-18

- Replaced the Flutter application with a Rust/Tauri desktop app and a
  shared Rust note core and CLI, preserving the black scanline/red theme.
- Added inline note and checklist editing, serialized autosave, recovery
  drafts, backup/restore, and legacy data/settings compatibility.
- Rebuilt Windows x64 CI and release packaging around Inno Setup and a
  separate portable ZIP; native Windows validation is pending CI and a field pass.

## 0.8.1 — 2026-11-18

- Closing after a failed save now keeps the app open until changes are saved
  or the user explicitly chooses to quit without saving.
- Failed permanent deletions stay queued and are retried instead of letting
  deleted notes reappear after restart.
- Notebook CLI commands no longer run while the window is open; help and
  version remain available.

## 0.7.0 — 2026-11-18

- The main screen now uses a compact tag panel, shortcut rows, and
  single-line notes. Tap a note to expand an inline editor; edits
  autosave as you type, with a delete icon in the expanded view.
- The tray icon now restores the window on a single click.
- Existing tags are suggested while entering comma-separated note tags.
- Settings can delete a tag group from every note; notes and their other
  tags stay intact, and the action asks for confirmation.
- Window size, position, and maximized state continue to be restored
  between launches; the standard Windows minimize and maximize controls
  remain available.

## 0.6.0 — 2026-11-03

- Going back from a note you edited now asks first — "Save and
  close", "Discard changes", or "Keep editing" — even though
  autosave has usually already saved the typing. Discarding puts
  the note back exactly as it was when you opened it. A note you
  only read (or edited back to its opened text) still leaves
  without asking, and the ✓ button still closes without asking.
- The window remembers its size and position: close TermiNote
  wherever it sits, at whatever size, and the next launch opens it
  in exactly the same place — maximized stays maximized, and a
  position left on a screen that is no longer plugged in is never
  restored off-screen.
- The installer is now built with Inno Setup, and updates install
  themselves: at launch TermiNote checks for a newer release, and
  when one exists it downloads the installer, saves your work,
  installs silently, and reopens — no clicks. Settings gains an
  "Install updates automatically" switch for turning this off;
  updating by hand from the releases page still works as before.

## 0.5.0 — 2026-11-02

- Markdown support in the editor: a new bar under the toolbar has an
  EDIT / PREVIEW switch and formatting buttons. PREVIEW shows the note
  rendered — headings, bold, italic, strikethrough, code, links,
  bullet and numbered lists, checklists, quotes, code blocks, and
  rules — in the usual black, white, and red theme. The buttons (B, I,
  H, </>, LINK, >, ☑) apply Markdown to the selected text, or the
  lines it touches, and pressing the same button again undoes it;
  Ctrl+B and Ctrl+I work too. The command line gains `format ID
  bold|italic|code|heading|link|quote|checklist` (the same formatting,
  applied to the whole note) and `render ID` (prints the note the way
  the preview shows it, without the markers). Notes were already
  stored as Markdown files, so no data changes and nothing to convert.
- The note editor now works like the Ferrite Markdown editor, in
  TermiNote's own theme (the rest of the program is unchanged): a
  SPLIT mode beside EDIT and PREVIEW showing the raw text and the
  rendered note side by side; syntax highlighting and a line-number
  gutter in the raw editor; an outline strip of the note's headings
  (click to jump); find-and-replace (Ctrl+H) with an optional pattern
  (`.*`) mode; go to line (Ctrl+G); duplicate line (Ctrl+Shift+D) and
  move lines (Alt+↑ / Alt+↓); brackets and quotes that close
  themselves and wrap a selection; `;date`, `;time`, and `;now`
  snippets; a table of contents built from the headings
  (Ctrl+Shift+U, or `toc ID` on the command line); Markdown tables in
  the preview, the plain rendering, and the new `export-html ID FILE`
  command, which writes the note as one themed, self-contained web
  page; a strikethrough button (and `format ID strike`); the heading
  button now steps #, ##, ###, then plain; link formatting on Ctrl+K;
  and a reading time in the count line.

## 0.4.1 — 2026-11-02

- The Settings screen's back button moved from the left side of its
  header to the right side. Nothing else changed.

## 0.4.0 — 2026-10-28

- Clicking the window's X button now asks what to do: minimize to the
  system tray, or quit. A "Don't ask again" checkbox in the dialog
  remembers the choice, and Settings gains the same choice as radio
  buttons ("When I click the X button": Ask every time / Quit /
  Minimize to the system tray), so a remembered choice can be changed.
  Quitting from the tray menu still always quits, and a remembered
  "minimize to tray" choice quits instead when the system tray setting
  is switched off.
- Drag and drop: dropping .md or .txt files onto the window adds them
  as notes. A file in TermiNote's own format keeps its title, tags,
  and pin; any other text file's first line becomes the title. The
  command line does the same with the new `add-file` command.
- Settings now lists every tag with its note count, and a tag can be
  renamed there on every note at once; renaming onto an existing tag
  merges the two.
- Editor: pressing F5 types the current date and time into the note
  at the cursor; the count under the editor now shows words as well
  as characters; and a new FILE button saves the note and shows its
  Markdown file in Explorer.
- Faster with large notebooks: the window opens straight away and
  the notes load in behind it, and searching reuses each note's
  prepared text instead of re-reading every note on each keystroke.
- The header's blinking cursor now pauses while the window is tucked
  in the tray or otherwise out of use.

## 0.3.0 — 2026-10-28

- Fixed: the backup safety check that refuses to copy notes into the
  notes folder itself could compare two different written forms of the
  same Windows folder path and let the backup through. Folder paths
  are now put into one canonical form before they are compared.
- Each note is now stored as its own Markdown (.md) file in a notes
  folder, with the note's details in a small header block at the top of
  the file. Existing notes are converted automatically the first time
  the new version runs, and the old notes file is kept as a backup
  copy. Trashed notes live in a trash subfolder, and a note's file is
  renamed when its title changes.
- Saving is quicker and the window stays smooth: only the notes that
  changed are written, and saving happens in the background instead of
  making the window wait on the disk.
- Confirmation dialogs before unsaved work is lost: closing a note with
  changes that have not saved yet (back button or Esc) asks "Save before
  closing?", and quitting the program with unsaved changes asks "Save
  before quitting?". Both offer save, discard, or stay. The editor's
  check button still saves and closes without asking.
- The layout now uses the full window width; the wide empty margins on
  either side of the old centered column are gone.
- Notes can be turned into lists: the editor toolbar gains "1." and "•"
  buttons that convert the selected lines (or the whole body) into a
  numbered or bullet list; pressing the same button again converts back
  to plain text. The command line gains `listify ID numbered|bullets|plain`.
- Minimize to the system tray: with the new Settings toggle on (the
  default), the minimize button tucks TermiNote into the tray by the
  clock. The tray icon's menu can open the program, start a new note,
  or quit (quit still asks about unsaved work first).
- Polish: cards now have a dark-red edge with a red side tick, the
  Add note button glows softly, and the background has a faint scanline
  texture.
- Deleting a note for good and emptying the trash in Settings now ask
  first, in a dialog that says plainly it cannot be undone.
- Settings can back up the whole notes folder — live notes and the
  trash — to a folder you choose ("Back up notes"), and restore a
  backup later ("Restore backup"): restored notes are added alongside
  your current ones with fresh ids, nothing is overwritten, files that
  cannot be read are skipped and reported, and backing up into the
  notes folder itself is refused.
- Note titles now keep their leading and trailing spaces when a note is
  saved and reopened (a title with edge spaces is stored quoted in the
  file header). Files written by earlier versions read exactly as before.
- The command line has a `version` command that prints the program
  version (the same text Settings shows under About).
- Importing an export no longer duplicates notes you already have (same
  title and same body): they are skipped, and the import message says
  how many notes were imported and how many were skipped.
- The command line now has automated tests covering every command —
  adding, listing, showing, editing, pinning, searching, list
  conversion, the trash round trip, delete-all, export and import,
  help, stats, and the error cases — run as part of the test suite.
- One TermiNote window at a time: starting the program again while it
  is already running brings the running window to the front instead of
  opening a second window over the same notes (two windows editing the
  same note could overwrite each other). Command-line calls are not
  affected and work as before, including while the window is open.
- The "Save before quitting?" prompt is now asked by the window itself
  whenever it is told to close — the close button, Alt+F4, and the
  tray menu's Quit all go through it — so the question cannot be
  skipped by a close route the program did not foresee. If the answer
  never comes back, the window closes anyway rather than trapping you
  in a program that cannot be quit.
- Find inside a note: Ctrl+F in the editor opens a find bar with a
  match count in plain words ("match 2 of 5", or "no matches") and
  previous/next buttons. Enter steps to the next match, Shift+Enter
  to the previous one, and Esc closes the bar. The search is a plain
  text search of the note's body, ignoring case.
- The note list can be driven from the keyboard: the up and down
  arrow keys move a highlight between cards (the highlighted card
  wears the same red edge as a hovered one), Enter opens the
  highlighted note, and Delete moves it to the trash with the usual
  undo. Moving the mouse over a card moves the highlight to it, so
  mouse and keyboard always agree on the current card. While you are
  typing in the search box, the arrow, Enter, and Delete keys belong
  to the search and do not touch the list.
- Crash recovery: while a note is being edited, a recovery copy of
  its latest text is kept alongside the autosave. If the program
  closes suddenly, the next start offers to recover each note whose
  kept text is newer than its saved text — "Recover unsaved work?" —
  and you can put the text back or throw it away. A normal close
  removes the recovery copy, so the offer only appears after a
  sudden close.

- Fixed: a note converted from the old single-file format could keep
  an unusable id of 0 until the next run; ids are now repaired during
  the conversion itself.
- Fixed: converting a note to a numbered or bullet list now tidies
  Windows-style line endings instead of leaving stray carriage
  returns in the converted text.
- Fixed: the text-size note in Settings could overflow its row at
  narrow window widths; it now wraps.

## 0.2.0 — 2026-10-28

Complete rewrite in Flutter. The program now looks like a mobile notepad
app inside a desktop window: a centered column, a header with a settings
gear, a toolbar with search, a red "Add note" button, "All Delete" and a
sort button, and rounded note cards with a timestamp row and edit/trash
buttons. Cards can be dragged to reorder them.

- The data file format is unchanged from 0.1.0, so notes written by 0.1.0
  are picked up automatically — nothing to convert, nothing to export
  first.
- Everything else from 0.1.0 is carried across: title and body per note,
  titles-only list, tags-only organisation (no folders), dark terminal
  theme (near-black, white text, red accent, Consolas monospace),
  autosave, pinning, search, trash with restore, text-size controls,
  character and word count, portable mode, corrupt-file quarantine, and
  the full command line.
- The command line is now part of the Flutter program itself: running
  `TermiNote.exe` with a command (for example `list` or `add`) prints to
  the terminal instead of opening the window.
- Zero external packages: the program depends only on the Flutter SDK.

## 0.1.0 — 2026-10-28

First release.

- Notes with a title and a body; the main list shows titles only, never body text.
- Organisation by tags only (sidebar filter with counts, "All notes" and "Untagged" views). No folders.
- Dark terminal theme: near-black background, white text, red accent, Consolas monospace throughout.
- Search across titles, bodies and tags.
- Autosave as you type (about 600 ms after the last change), with a "Saved" time indicator; Ctrl+S saves immediately; saving is atomic (temp file then rename).
- Pin notes to the top of the list; sort by modified (newest first), title or created.
- Trash with restore: delete, undo delete (Ctrl+Shift+Z), restore, delete-forever, empty-trash, delete-all.
- Text size controls (A− / A+), character and word count, per-control tooltips, F1 built-in help, About box.
- Drag and drop import of `.txt` / `.md` files as notes and `.json` exports as merged notes.
- Full command line with parity for every operation, `--json` output on list/show/search/tags/stats, plain-word errors and exit codes 0/1/2.
- Settings (window position and size, text size, last note, last tag filter, sort) restored on start.
- Portable mode via `portable.txt` beside the program; otherwise data in `%LOCALAPPDATA%\TermiNote`.
- Damaged data files are quarantined (renamed with `.corrupt-` plus a timestamp) instead of being lost.
- Windows 10/11 x64 only; release assets are exactly `TermiNote-Setup-x64.exe` and `TermiNote-Portable-x64.zip`.
- No update checker in this version; the program works fully offline.

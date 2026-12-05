# TermiNote project rules

- Supported desktop target: Windows 11 x64 only.
- App logic, UI components, storage, Markdown, CLI, and lifecycle code are Rust. The UI is Dioxus compiled to WebAssembly and hosted by Tauri; CSS is used for presentation. Do not reintroduce Flutter or Dart.
- Terminal Green (near-black scanline, green monospace text and accent) is the default theme unless the user requests a redesign. Themes are registered in `ui/src/theme.rs`, rendered via `:root[data-theme="id"]` blocks in `ui/assets/styles.css` that override the 16 shared CSS custom properties, and applied with live preview from Settings or the once-only first-launch prompt.
- Hide scrollbar indicators without disabling list, settings, or editor scrolling.
- Keep the three-dot menu at the top of the window with only Recycle Bin and Delete All Notes.
- Apply the text-size setting to all app text, not only note bodies.
- Keep note data local. Notes use Markdown files; preserve legacy `notes.json` migration and the previous settings shape.
- GUI and CLI must use the shared `terminote-core` crate and the same data lock.
- Keep saves atomic and serialized. Never discard a failed edit without retaining a recovery draft.
- Tray Quit must flush pending edits and exit without reopening the main window.
- Keep user data when uninstalling. Permanent deletion must remain explicit.
- Release assets are exactly `TermiNote-Setup-x64.exe` and `TermiNote-Portable-x64.zip`; no ARM64 artifacts.
- Do not start a performance rewrite until profiling establishes a bottleneck.
- Run core tests, UI tests, and the UI check for changes; rely on Windows x64 CI for native packaging.

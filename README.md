# Meowmory

A small, good-looking clipboard history for Windows 11. It lives in the system tray, keeps your
10 most recent clips one shortcut away, and archives everything else as plain Markdown files.

<img src="assets/mark.svg" width="96" alt="Meowmory icon: a cat wearing glasses">

## Features

- **Quick panel**: `Win + Alt + V` or click the tray icon. Press `1`-`9`/`0` to copy a clip again,
  arrows + `Enter`, `Del` to delete, `Esc` to close. Then just `Ctrl + V`.
- **Full window**: categories (Text, Links, Code, Images), search (`Ctrl + F`), detail view, settings.
- **Markdown archive**: clips that leave the recent list are saved to `Documents\Meowmory\YYYY-MM-DD\`,
  one `.md` per clip (YAML header + the exact content; code fenced with its language; images as `.png`).
- **Limits** by count, age and folder size; Meowmory shows what would be deleted before applying.
- **Privacy**: content flagged by password managers (`ExcludeClipboardContentFromMonitorProcessing`,
  `CanIncludeInClipboardHistory = 0`, `Clipboard Viewer Ignore`) is never stored. Nothing leaves your machine.
- **Light**: about 5 MB of memory while idle in the tray; the UI is created on demand.
- English and Portuguese, light and dark themes, Mica/Acrylic on Windows 11.

## Install

Download `Meowmory_1.0.0_x64-setup.exe` from the [releases](../../releases) page (per-user install, no admin).

## Build

Requirements: Rust (stable, MSVC), Node 20+, pnpm, `cargo install tauri-cli --version "^2"`.

```bash
pnpm install
cargo test --manifest-path src-tauri/Cargo.toml
pnpm check && pnpm test
cargo tauri dev      # development
cargo tauri build    # installer in src-tauri/target/release/bundle/nsis/
```

Set `MEOWMORY_DATA_DIR` and `MEOWMORY_ARCHIVE_DIR` to keep development data away from your real history;
`MEOWMORY_SOLID=1` disables Mica/Acrylic.

## License

[Apache License 2.0](LICENSE)

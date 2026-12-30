# Libraries kept here

Copies of two published crates, with fixes for freezes of the main window on
Windows that came out in later versions. Everything else in them is as
published (examples and lock files left out). Drop them, and the
`[patch.crates-io]` entries in `Cargo.toml`, once Tauri itself is updated to a
version that has the fixes.

| Crate | Fix | From |
|---|---|---|
| `tao` 0.34.8 | The keyboard state is no longer locked while Windows may call the window back (gaining focus, keys, IME) | tauri-apps/tao pull 1215 |
| `tao` 0.34.8 | An event is queued before the main thread is told of it, which never waits for one | tauri-apps/tao pull 1394 |
| `tauri-runtime-wry` 2.10.1 | A web view's window number is no longer locked while the view is worked on; its focus events need the same lock | tauri-apps/tauri pull 16510 |
| `tauri-runtime-wry` 2.10.1 | The same for `reparent` and `cookies_for_url` | ours; tauri-apps/tauri issue 15489 |

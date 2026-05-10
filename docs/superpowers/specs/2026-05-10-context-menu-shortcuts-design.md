# Context Menu & Shortcuts Design

**Date:** 2026-05-10  
**Scope:** Per-file context menu, background context menu, keyboard shortcuts

---

## State Changes

Add to `AppState` in `src/app.rs`:

```rust
pub selected_entry: Option<FileEntry>,
pub clipboard: Option<(ClipOp, PathBuf)>,

pub enum ClipOp { Cut, Copy }
```

- `selected_entry` — updated on every `connect_row_selected` in `column.rs`
- `clipboard` — internal only (not system clipboard); persists until overwritten or consumed by Cut+Paste

---

## Per-File Context Menu

Replace `gtk4::Popover` + manual buttons with `gtk4::PopoverMenu` backed by `gio::Menu`.  
Each row gets a `gio::SimpleActionGroup` scoped to that entry.

### Menu Structure

```
Open                                file.open
Open in Terminal                    file.open-terminal
────────────────────────────────────
Cut                       Ctrl+X    file.cut
Copy                      Ctrl+C    file.copy
Copy Path                           file.copy-path
────────────────────────────────────
Rename                    F2        file.rename
────────────────────────────────────
Move to Trash             Del       file.trash
Delete Permanently        Shift+Del file.delete
────────────────────────────────────
Compress…                           file.compress   (hidden if .zip)
Extract Here                        file.extract    (shown only if .zip)
```

### Action Implementations

| Action | Implementation |
|--------|---------------|
| `file.open` | `std::process::Command::new("xdg-open").arg(&path).spawn()` |
| `file.open-terminal` | detect terminal → launch with `--working-directory` set to file's parent |
| `file.cut` | write `(ClipOp::Cut, path)` to `AppState.clipboard` |
| `file.copy` | write `(ClipOp::Copy, path)` to `AppState.clipboard` |
| `file.copy-path` | write path string to `gdk4::Clipboard` (system, text only) |
| `file.rename` | show existing rename dialog |
| `file.trash` | `fs::ops::trash()` |
| `file.delete` | `fs::ops::delete_permanently()` |
| `file.compress` | `fs::archives::compress_to_zip(path, same_dir)` |
| `file.extract` | `fs::archives::extract_zip(path, same_dir)` |

### Terminal Detection

```
$TERMINAL env var → foot → kitty → alacritty → xterm
```

Try each via `which` or attempt spawn; use first that resolves.

---

## Background Context Menu

`GestureClick` (button 3) on the `ListBox` widget itself.  
Hit-test on press: if pointer is over a row, let row gesture handle it and return.  
If empty space, show background `PopoverMenu` anchored to click position.

### Menu Structure

```
New Folder      bg.new-folder
Paste           bg.paste        (insensitive if AppState.clipboard is None)
```

### Action Implementations

| Action | Implementation |
|--------|---------------|
| `bg.new-folder` | prompt for name via inline dialog → `fs::ops::create_dir()` |
| `bg.paste` | `ClipOp::Copy` → `fs::ops::copy(src, current_dir/filename)`; `ClipOp::Cut` → `fs::ops::move_entry(src, current_dir/filename)` then clear clipboard |

---

## Keyboard Shortcuts

Single `EventControllerKey` on `adw::ApplicationWindow`.  
File-targeted shortcuts are no-ops when `AppState.selected_entry` is `None`.

| Key | Action |
|-----|--------|
| `F2` | Rename selected (show rename dialog) |
| `Delete` | Trash selected |
| `Shift+Delete` | Delete permanently selected |
| `F5` | Refresh — reload from `current_path` at depth 0 |
| `Alt+Left` | Back (same as back button) |
| `Alt+Right` | Forward (same as forward button) |
| `Alt+Up` | Navigate to parent directory |
| `Ctrl+L` | Focus address bar + select-all text |
| `Ctrl+C` | Copy selected → `AppState.clipboard` |
| `Ctrl+X` | Cut selected → `AppState.clipboard` |
| `Ctrl+V` | Paste clipboard into `current_path` |
| `Enter` | Open selected: `xdg-open` for files, navigate for dirs |

`F5` clears all miller columns past index 0 and reloads.

---

## Files to Change

| File | Change |
|------|--------|
| `src/app.rs` | Add `selected_entry`, `clipboard`, `ClipOp` |
| `src/ui/miller/column.rs` | Replace popover, add bg gesture, update `selected_entry` on select |
| `src/ui/window.rs` | Extend `EventControllerKey` with all new shortcuts |
| `src/fs/ops.rs` | Add `open_default()`, `open_terminal()` |
| `src/fs/archives.rs` | Add `compress_to_zip()`, `extract_zip()` if not present |

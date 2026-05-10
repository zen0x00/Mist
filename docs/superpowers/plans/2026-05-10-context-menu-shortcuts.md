# Context Menu & Shortcuts Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add Nautilus-parity context menus (per-file + background) and keyboard shortcuts to Mist.

**Architecture:** `AppState` gains `selected_entry` + `clipboard` fields; `column.rs` replaces the manual `gtk4::Popover` with a proper `gtk4::PopoverMenu` backed by `gio::Menu` with a `gio::SimpleActionGroup` per row; a background gesture on `ListBox` handles right-click on empty space; `window.rs` key controller is extended for all shortcuts.

**Tech Stack:** Rust, gtk4-rs, libadwaita, gio (re-exported from gtk4), glib, gdk4, tokio, zip crate (already in Cargo.toml)

---

## File Map

| File | Change |
|------|--------|
| `src/app.rs` | Add `ClipOp` enum; add `selected_entry`, `clipboard` fields to `AppState`; add `go_parent()` method |
| `src/ui/dialogs.rs` | Change `show_rename_dialog` + `show_new_folder_dialog` parent param to `Option<&gtk4::Window>` |
| `src/fs/ops.rs` | Add `open_default()`, `open_terminal()`, `detect_terminal()` |
| `src/fs/archives.rs` | Add `compress_to_zip()` |
| `src/ui/miller/column.rs` | Replace `show_context_menu`, add bg gesture, update `selected_entry` on row-select |
| `src/ui/window.rs` | Extend `EventControllerKey` closure with all new shortcuts |

---

## Task 1: AppState additions

**Files:**
- Modify: `src/app.rs`

- [ ] **Step 1: Add ClipOp enum and new AppState fields**

Replace the `AppState` struct definition (after the existing `use` imports) with:

```rust
use crate::fs::FileEntry;

#[derive(Clone, Debug)]
pub enum ClipOp {
    Cut,
    Copy,
}

pub struct AppState {
    pub current_path: PathBuf,
    pub history: Vec<PathBuf>,
    pub history_index: usize,
    pub selection: Option<PathBuf>,
    pub search_active: bool,
    pub show_hidden: bool,
    pub selected_entry: Option<FileEntry>,
    pub clipboard: Option<(ClipOp, PathBuf)>,
    pub on_navigate: Option<Box<dyn Fn(&PathBuf, bool, bool)>>,
}
```

- [ ] **Step 2: Initialize new fields in AppState::new()**

In `AppState::new()`, add after `on_navigate: None,`:

```rust
selected_entry: None,
clipboard: None,
```

- [ ] **Step 3: Add go_parent() method**

Add after `go_forward()` in the `impl AppState` block:

```rust
pub fn go_parent(&mut self) -> Option<PathBuf> {
    let parent = self.current_path.parent()?.to_path_buf();
    self.navigate(parent.clone());
    Some(parent)
}
```

- [ ] **Step 4: Write unit tests**

Add at the bottom of `src/app.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_parent_returns_parent() {
        let mut state = AppState::new();
        state.current_path = PathBuf::from("/home/user/docs");
        let parent = state.go_parent();
        assert_eq!(parent, Some(PathBuf::from("/home/user")));
        assert_eq!(state.current_path, PathBuf::from("/home/user"));
    }

    #[test]
    fn go_parent_at_root_returns_none() {
        let mut state = AppState::new();
        state.current_path = PathBuf::from("/");
        assert_eq!(state.go_parent(), None);
    }

    #[test]
    fn clipboard_cut_copy_roundtrip() {
        let mut state = AppState::new();
        assert!(state.clipboard.is_none());
        state.clipboard = Some((ClipOp::Cut, PathBuf::from("/tmp/file.txt")));
        let clip = state.clipboard.take();
        assert!(matches!(clip, Some((ClipOp::Cut, _))));
        assert!(state.clipboard.is_none());
    }
}
```

- [ ] **Step 5: Run tests**

```bash
cargo test -p mist 2>&1 | tail -20
```

Expected: all tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/app.rs
git commit -m "feat: add ClipOp, selected_entry, clipboard, go_parent to AppState"
```

---

## Task 2: Update dialogs.rs parent signatures

**Files:**
- Modify: `src/ui/dialogs.rs`

- [ ] **Step 1: Update show_rename_dialog signature**

Change:
```rust
pub async fn show_rename_dialog(
    parent: &impl IsA<Window>,
    current_name: &str,
) -> Option<String> {
```
To:
```rust
pub async fn show_rename_dialog(
    parent: Option<&gtk4::Window>,
    current_name: &str,
) -> Option<String> {
```

Inside the function, change the `input_window` call from:
```rust
let dialog = input_window("Rename", Some(parent), 320);
```
To:
```rust
let dialog = input_window("Rename", parent, 320);
```

- [ ] **Step 2: Update show_new_folder_dialog signature**

Change:
```rust
pub async fn show_new_folder_dialog(parent: &impl IsA<Window>) -> Option<String> {
```
To:
```rust
pub async fn show_new_folder_dialog(parent: Option<&gtk4::Window>) -> Option<String> {
```

Inside the function, change the `input_window` call from:
```rust
let dialog = input_window("New Folder", Some(parent), 320);
```
To:
```rust
let dialog = input_window("New Folder", parent, 320);
```

- [ ] **Step 3: Verify it compiles**

```bash
cargo check 2>&1 | grep -E "error|warning: unused" | head -20
```

Expected: no errors. (There will be warnings about `Some(parent)` callers elsewhere if any — but currently no callers exist outside dialogs.rs itself.)

- [ ] **Step 4: Commit**

```bash
git add src/ui/dialogs.rs
git commit -m "refactor: update dialog parent params to Option<&gtk4::Window>"
```

---

## Task 3: fs/ops.rs — open_default, open_terminal

**Files:**
- Modify: `src/fs/ops.rs`

- [ ] **Step 1: Add detect_terminal, open_default, open_terminal**

Append to the end of `src/fs/ops.rs`:

```rust
pub fn open_default(path: &PathBuf) {
    let _ = std::process::Command::new("xdg-open")
        .arg(path)
        .spawn();
}

pub fn open_terminal(dir: &PathBuf) {
    let terminal = detect_terminal();
    let result = match terminal.as_str() {
        "foot" => std::process::Command::new("foot")
            .arg("--working-directory")
            .arg(dir)
            .spawn(),
        "kitty" => std::process::Command::new("kitty")
            .arg("-d")
            .arg(dir)
            .spawn(),
        "alacritty" => std::process::Command::new("alacritty")
            .arg("--working-directory")
            .arg(dir)
            .spawn(),
        _ => std::process::Command::new(&terminal)
            .current_dir(dir)
            .spawn(),
    };
    if let Err(e) = result {
        tracing::warn!("open_terminal failed: {}", e);
    }
}

fn detect_terminal() -> String {
    if let Ok(t) = std::env::var("TERMINAL") {
        if !t.is_empty() {
            return t;
        }
    }
    for candidate in &["foot", "kitty", "alacritty", "xterm"] {
        if std::process::Command::new("which")
            .arg(candidate)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return candidate.to_string();
        }
    }
    "xterm".to_string()
}
```

- [ ] **Step 2: Write unit test for detect_terminal**

Add at the bottom of `src/fs/ops.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_terminal_uses_env_var() {
        std::env::set_var("TERMINAL", "my-custom-term");
        let t = detect_terminal();
        std::env::remove_var("TERMINAL");
        assert_eq!(t, "my-custom-term");
    }

    #[test]
    fn detect_terminal_skips_empty_env_var() {
        std::env::set_var("TERMINAL", "");
        let t = detect_terminal();
        std::env::remove_var("TERMINAL");
        // Falls through to which-check or xterm — either way not empty
        assert!(!t.is_empty());
    }
}
```

- [ ] **Step 3: Run tests**

```bash
cargo test -p mist fs::ops 2>&1 | tail -10
```

Expected: 2 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/fs/ops.rs
git commit -m "feat: add open_default, open_terminal, detect_terminal to fs/ops"
```

---

## Task 4: fs/archives.rs — compress_to_zip

**Files:**
- Modify: `src/fs/archives.rs`

- [ ] **Step 1: Add compress_to_zip**

Append to `src/fs/archives.rs`:

```rust
pub async fn compress_to_zip(path: &PathBuf) -> Result<PathBuf, ArchiveError> {
    let path = path.clone();
    tokio::task::spawn_blocking(move || {
        let zip_path = path.with_extension("zip");
        let file = std::fs::File::create(&zip_path)?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        if path.is_dir() {
            compress_dir_to_zip(&path, &path, &mut zip, options)?;
        } else {
            let name = path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            zip.start_file(&name, options)?;
            let mut src = std::fs::File::open(&path)?;
            std::io::copy(&mut src, &mut zip)?;
        }

        zip.finish()?;
        Ok(zip_path)
    })
    .await
    .map_err(|e| ArchiveError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
}

fn compress_dir_to_zip(
    base: &PathBuf,
    dir: &PathBuf,
    zip: &mut zip::ZipWriter<std::fs::File>,
    options: zip::write::SimpleFileOptions,
) -> Result<(), ArchiveError> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path);
        let name = rel.to_string_lossy().into_owned();
        if path.is_dir() {
            zip.add_directory(&name, options)?;
            compress_dir_to_zip(base, &path, zip, options)?;
        } else {
            zip.start_file(&name, options)?;
            let mut f = std::fs::File::open(&path)?;
            std::io::copy(&mut f, zip)?;
        }
    }
    Ok(())
}
```

- [ ] **Step 2: Write unit test**

Add to `src/fs/archives.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn compress_single_file_creates_zip() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("hello.txt");
        std::fs::write(&file_path, b"hello world").unwrap();

        let zip_path = compress_to_zip(&file_path).await.unwrap();
        assert!(zip_path.exists());
        assert_eq!(zip_path.extension().unwrap(), "zip");

        let file = std::fs::File::open(&zip_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        assert_eq!(archive.len(), 1);
        let entry = archive.by_index(0).unwrap();
        assert_eq!(entry.name(), "hello.txt");
    }
}
```

- [ ] **Step 3: Add tempfile dev dependency (if not present)**

Check `Cargo.toml`:
```bash
grep "tempfile" /home/aman/Repos/files-app/Cargo.toml
```

If not present, add to `Cargo.toml`:
```toml
[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 4: Run test**

```bash
cargo test -p mist fs::archives 2>&1 | tail -10
```

Expected: test passes.

- [ ] **Step 5: Commit**

```bash
git add src/fs/archives.rs Cargo.toml Cargo.lock
git commit -m "feat: add compress_to_zip to fs/archives"
```

---

## Task 5: column.rs — per-file PopoverMenu + background gesture + selected_entry

**Files:**
- Modify: `src/ui/miller/column.rs`

- [ ] **Step 1: Update imports**

Replace the existing `use` block at the top of `src/ui/miller/column.rs` with:

```rust
use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow};
use gtk4::gio;
use glib::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use tokio::runtime::Runtime;
use glib;
use crate::app::State;
use crate::fs::FileEntry;
use super::MillerState;
```

- [ ] **Step 2: Update selected_entry on row-select**

In the `connect_row_selected` closure (currently at line ~86), add as the very first line inside the `if let Some(entry) = entries.get(index)` block:

```rust
app_state.borrow_mut().selected_entry = Some(entry.clone());
```

So the block begins:
```rust
if let Some(entry) = entries.get(index) {
    app_state.borrow_mut().selected_entry = Some(entry.clone());
    // ... existing navigation code continues
```

- [ ] **Step 3: Wire right-click to pass app_state**

In `build_column`, the right-click setup (currently ~line 65) reads:
```rust
right_click.connect_released(move |_, _, _, _| {
    show_context_menu(&entry_clone, &row_ref, &rt_clone);
});
```

Change to (also clone `app_state` before the loop as `app_state_outer = app_state.clone()`):

Before the `for entry in entries.iter()` loop, add:
```rust
let app_state_outer = app_state.clone();
```

Then inside the loop, before the `right_click` block, clone it per-entry:
```rust
let app_state_for_menu = app_state_outer.clone();
```

Then wire:
```rust
right_click.connect_released(move |_, _, _, _| {
    show_context_menu(&entry_clone, &row_ref, &rt_clone, app_state_for_menu.clone());
});
```

- [ ] **Step 4: Add background gesture on ListBox**

After `list.append(&row);` (end of the for loop) and before the `connect_row_selected` block, add:

```rust
{
    let list_ref = list.clone();
    let state_bg = app_state.clone();
    let rt_bg = rt.clone();
    let bg_click = gtk4::GestureClick::new();
    bg_click.set_button(3);
    bg_click.connect_released(move |_, _, x, y| {
        if list_ref.row_at_y(y as i32).is_none() {
            show_background_menu(&list_ref, x, y, state_bg.clone(), rt_bg.clone());
        }
    });
    list.add_controller(bg_click);
}
```

- [ ] **Step 5: Replace show_context_menu with PopoverMenu implementation**

Delete the entire `fn show_context_menu` function and the `async fn confirm_delete_simple` function (lines ~157–346 in the original), then replace with:

```rust
fn show_context_menu(
    entry: &FileEntry,
    row_widget: &gtk4::ListBoxRow,
    rt: &Arc<Runtime>,
    app_state: State,
) {
    let ext = entry.path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let is_zip = ext == "zip";

    let menu = gio::Menu::new();

    let s1 = gio::Menu::new();
    s1.append(Some("Open"), Some("ctx.open"));
    s1.append(Some("Open in Terminal"), Some("ctx.open-terminal"));
    menu.append_section(None, &s1);

    let s2 = gio::Menu::new();
    {
        let item = gio::MenuItem::new(Some("Cut"), Some("ctx.cut"));
        item.set_attribute_value("accel", Some(&"<Control>x".to_variant()));
        s2.append_item(&item);
    }
    {
        let item = gio::MenuItem::new(Some("Copy"), Some("ctx.copy"));
        item.set_attribute_value("accel", Some(&"<Control>c".to_variant()));
        s2.append_item(&item);
    }
    s2.append(Some("Copy Path"), Some("ctx.copy-path"));
    menu.append_section(None, &s2);

    let s3 = gio::Menu::new();
    {
        let item = gio::MenuItem::new(Some("Rename"), Some("ctx.rename"));
        item.set_attribute_value("accel", Some(&"F2".to_variant()));
        s3.append_item(&item);
    }
    menu.append_section(None, &s3);

    let s4 = gio::Menu::new();
    {
        let item = gio::MenuItem::new(Some("Move to Trash"), Some("ctx.trash"));
        item.set_attribute_value("accel", Some(&"Delete".to_variant()));
        s4.append_item(&item);
    }
    {
        let item = gio::MenuItem::new(Some("Delete Permanently"), Some("ctx.delete"));
        item.set_attribute_value("accel", Some(&"<Shift>Delete".to_variant()));
        s4.append_item(&item);
    }
    menu.append_section(None, &s4);

    let s5 = gio::Menu::new();
    if is_zip {
        s5.append(Some("Extract Here"), Some("ctx.extract"));
    } else {
        s5.append(Some("Compress\u{2026}"), Some("ctx.compress"));
    }
    menu.append_section(None, &s5);

    let popover = gtk4::PopoverMenu::from_model(Some(&menu));
    popover.set_parent(row_widget);

    let group = gio::SimpleActionGroup::new();

    // ctx.open
    {
        let path = entry.path.clone();
        let a = gio::SimpleAction::new("open", None);
        a.connect_activate(move |_, _| {
            crate::fs::ops::open_default(&path);
        });
        group.add_action(&a);
    }

    // ctx.open-terminal
    {
        let path = entry.path.clone();
        let a = gio::SimpleAction::new("open-terminal", None);
        a.connect_activate(move |_, _| {
            let dir = if path.is_dir() {
                path.clone()
            } else {
                path.parent().unwrap_or(std::path::Path::new("/")).to_path_buf()
            };
            crate::fs::ops::open_terminal(&dir);
        });
        group.add_action(&a);
    }

    // ctx.cut
    {
        let path = entry.path.clone();
        let state = app_state.clone();
        let a = gio::SimpleAction::new("cut", None);
        a.connect_activate(move |_, _| {
            state.borrow_mut().clipboard = Some((crate::app::ClipOp::Cut, path.clone()));
        });
        group.add_action(&a);
    }

    // ctx.copy
    {
        let path = entry.path.clone();
        let state = app_state.clone();
        let a = gio::SimpleAction::new("copy", None);
        a.connect_activate(move |_, _| {
            state.borrow_mut().clipboard = Some((crate::app::ClipOp::Copy, path.clone()));
        });
        group.add_action(&a);
    }

    // ctx.copy-path
    {
        let path = entry.path.clone();
        let a = gio::SimpleAction::new("copy-path", None);
        a.connect_activate(move |_, _| {
            if let Some(display) = gtk4::gdk::Display::default() {
                display.clipboard().set_text(&path.to_string_lossy());
            }
        });
        group.add_action(&a);
    }

    // ctx.rename
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let row_ref = row_widget.clone();
        let a = gio::SimpleAction::new("rename", None);
        a.connect_activate(move |_, _| {
            let path = path.clone();
            let name = name.clone();
            let rt = rt.clone();
            let win = row_ref.root().and_downcast::<gtk4::Window>();
            glib::spawn_future_local(async move {
                if let Some(new_name) = crate::ui::dialogs::show_rename_dialog(win.as_ref(), &name).await {
                    let dst = path.parent()
                        .unwrap_or(std::path::Path::new("/"))
                        .join(&new_name);
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::rename(&path, &dst).await {
                            tracing::warn!("Rename failed: {}", e);
                        }
                    });
                }
            });
        });
        group.add_action(&a);
    }

    // ctx.trash
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let row_ref = row_widget.clone();
        let a = gio::SimpleAction::new("trash", None);
        a.connect_activate(move |_, _| {
            let path = path.clone();
            let name = name.clone();
            let rt = rt.clone();
            let widget = row_ref.clone().upcast::<gtk4::Widget>();
            glib::spawn_future_local(async move {
                if crate::ui::dialogs::confirm_delete(&widget, &name, false).await {
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::trash(&path).await {
                            tracing::warn!("Trash failed: {}", e);
                        }
                    });
                }
            });
        });
        group.add_action(&a);
    }

    // ctx.delete
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let row_ref = row_widget.clone();
        let a = gio::SimpleAction::new("delete", None);
        a.connect_activate(move |_, _| {
            let path = path.clone();
            let name = name.clone();
            let rt = rt.clone();
            let widget = row_ref.clone().upcast::<gtk4::Widget>();
            glib::spawn_future_local(async move {
                if crate::ui::dialogs::confirm_delete(&widget, &name, true).await {
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::delete_permanently(&path).await {
                            tracing::warn!("Delete permanently failed: {}", e);
                        }
                    });
                }
            });
        });
        group.add_action(&a);
    }

    // ctx.compress
    {
        let path = entry.path.clone();
        let rt = rt.clone();
        let a = gio::SimpleAction::new("compress", None);
        a.connect_activate(move |_, _| {
            let path = path.clone();
            let rt = rt.clone();
            rt.spawn(async move {
                if let Err(e) = crate::fs::archives::compress_to_zip(&path).await {
                    tracing::warn!("Compress failed: {}", e);
                }
            });
        });
        group.add_action(&a);
    }

    // ctx.extract
    {
        let path = entry.path.clone();
        let rt = rt.clone();
        let a = gio::SimpleAction::new("extract", None);
        a.connect_activate(move |_, _| {
            let path = path.clone();
            let rt = rt.clone();
            rt.spawn(async move {
                let dest = path.parent()
                    .unwrap_or(std::path::Path::new("/"))
                    .to_path_buf();
                if let Err(e) = crate::fs::archives::extract_archive(&path, &dest).await {
                    tracing::warn!("Extract failed: {}", e);
                }
            });
        });
        group.add_action(&a);
    }

    row_widget.insert_action_group("ctx", Some(&group));
    popover.popup();
}
```

- [ ] **Step 6: Add show_background_menu function**

Append after `show_context_menu`:

```rust
fn show_background_menu(
    list: &gtk4::ListBox,
    x: f64,
    y: f64,
    app_state: State,
    rt: Arc<Runtime>,
) {
    let has_clipboard = app_state.borrow().clipboard.is_some();

    let menu = gio::Menu::new();
    menu.append(Some("New Folder"), Some("bg.new-folder"));
    {
        let item = gio::MenuItem::new(Some("Paste"), Some("bg.paste"));
        menu.append_item(&item);
    }

    let popover = gtk4::PopoverMenu::from_model(Some(&menu));
    popover.set_parent(list);
    let rect = gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
    popover.set_pointing_to(Some(&rect));

    let group = gio::SimpleActionGroup::new();

    // bg.new-folder
    {
        let state = app_state.clone();
        let rt = rt.clone();
        let list_ref = list.clone();
        let a = gio::SimpleAction::new("new-folder", None);
        a.connect_activate(move |_, _| {
            let state = state.clone();
            let rt = rt.clone();
            let win = list_ref.root().and_downcast::<gtk4::Window>();
            glib::spawn_future_local(async move {
                if let Some(name) = crate::ui::dialogs::show_new_folder_dialog(win.as_ref()).await {
                    let dir = state.borrow().current_path.join(&name);
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::create_dir(&dir).await {
                            tracing::warn!("Create dir failed: {}", e);
                        }
                    });
                }
            });
        });
        group.add_action(&a);
    }

    // bg.paste
    {
        let state = app_state.clone();
        let rt = rt.clone();
        let paste_action = gio::SimpleAction::new("paste", None);
        paste_action.set_enabled(has_clipboard);
        paste_action.connect_activate(move |_, _| {
            let clip = state.borrow_mut().clipboard.take();
            if let Some((op, src)) = clip {
                let filename = src.file_name()
                    .map(|n| n.to_os_string())
                    .unwrap_or_default();
                let dest = state.borrow().current_path.join(filename);
                let rt = rt.clone();
                rt.spawn(async move {
                    let result = match op {
                        crate::app::ClipOp::Copy => {
                            crate::fs::ops::copy(&src, &dest).await.map(|_| ())
                        }
                        crate::app::ClipOp::Cut => {
                            crate::fs::ops::move_entry(&src, &dest).await
                        }
                    };
                    if let Err(e) = result {
                        tracing::warn!("Paste failed: {}", e);
                    }
                });
            }
        });
        group.add_action(&paste_action);
    }

    list.insert_action_group("bg", Some(&group));
    popover.popup();
}
```

- [ ] **Step 7: Verify it compiles**

```bash
cargo check 2>&1 | grep "error" | head -20
```

Expected: no errors.

- [ ] **Step 8: Commit**

```bash
git add src/ui/miller/column.rs
git commit -m "feat: replace context menu with gio::Menu PopoverMenu, add bg gesture"
```

---

## Task 6: window.rs — extend key controller

**Files:**
- Modify: `src/ui/window.rs`

- [ ] **Step 1: Clone window and breadcrumb before the key controller block**

Find the key controller block in `window.rs` (starts with `let controller = gtk4::EventControllerKey::new();`). Before that block, add:

```rust
let window_ref: gtk4::Window = window.clone().upcast();
let breadcrumb_ref = toolbar_widgets.breadcrumb.clone();
```

- [ ] **Step 2: Replace the key controller block**

Replace the entire existing `EventControllerKey` block (the one currently only handling Ctrl+H) with:

```rust
{
    let state = state.clone();
    let miller_state_ref = miller_widget.miller_state.clone();
    let rt = rt.clone();
    let win = window_ref.clone();
    let breadcrumb = breadcrumb_ref.clone();
    let controller = gtk4::EventControllerKey::new();
    controller.connect_key_pressed(move |_, key, _, mods| {
        let ctrl = mods.contains(gdk4::ModifierType::CONTROL_MASK);
        let shift = mods.contains(gdk4::ModifierType::SHIFT_MASK);
        let alt = mods.contains(gdk4::ModifierType::ALT_MASK);
        let no_mods = !ctrl && !shift && !alt;

        match key {
            // Ctrl+H — toggle hidden
            gdk4::Key::h if ctrl && !shift && !alt => {
                let path = state.borrow().current_path.clone();
                state.borrow_mut().toggle_hidden();
                super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                return glib::Propagation::Stop;
            }

            // F5 — refresh
            gdk4::Key::F5 if no_mods => {
                let path = state.borrow().current_path.clone();
                super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                return glib::Propagation::Stop;
            }

            // Alt+Left — back
            gdk4::Key::Left if alt && !ctrl && !shift => {
                let new_path = state.borrow_mut().go_back();
                if let Some(path) = new_path {
                    super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                }
                return glib::Propagation::Stop;
            }

            // Alt+Right — forward
            gdk4::Key::Right if alt && !ctrl && !shift => {
                let new_path = state.borrow_mut().go_forward();
                if let Some(path) = new_path {
                    super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                }
                return glib::Propagation::Stop;
            }

            // Alt+Up — parent
            gdk4::Key::Up if alt && !ctrl && !shift => {
                let new_path = state.borrow_mut().go_parent();
                if let Some(path) = new_path {
                    super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                }
                return glib::Propagation::Stop;
            }

            // Ctrl+L — focus address bar
            gdk4::Key::l if ctrl && !shift && !alt => {
                breadcrumb.grab_focus();
                breadcrumb.select_region(0, -1);
                return glib::Propagation::Stop;
            }

            // Ctrl+C — copy
            gdk4::Key::c if ctrl && !shift && !alt => {
                let entry = state.borrow().selected_entry.clone();
                if let Some(e) = entry {
                    state.borrow_mut().clipboard = Some((crate::app::ClipOp::Copy, e.path));
                }
                return glib::Propagation::Stop;
            }

            // Ctrl+X — cut
            gdk4::Key::x if ctrl && !shift && !alt => {
                let entry = state.borrow().selected_entry.clone();
                if let Some(e) = entry {
                    state.borrow_mut().clipboard = Some((crate::app::ClipOp::Cut, e.path));
                }
                return glib::Propagation::Stop;
            }

            // Ctrl+V — paste
            gdk4::Key::v if ctrl && !shift && !alt => {
                let clip = state.borrow_mut().clipboard.take();
                if let Some((op, src)) = clip {
                    let filename = src.file_name()
                        .map(|n| n.to_os_string())
                        .unwrap_or_default();
                    let dest = state.borrow().current_path.join(filename);
                    let rt = rt.clone();
                    rt.spawn(async move {
                        let result = match op {
                            crate::app::ClipOp::Copy => {
                                crate::fs::ops::copy(&src, &dest).await.map(|_| ())
                            }
                            crate::app::ClipOp::Cut => {
                                crate::fs::ops::move_entry(&src, &dest).await
                            }
                        };
                        if let Err(e) = result {
                            tracing::warn!("Paste failed: {}", e);
                        }
                    });
                }
                return glib::Propagation::Stop;
            }

            // F2 — rename selected
            gdk4::Key::F2 if no_mods => {
                let entry = state.borrow().selected_entry.clone();
                if let Some(e) = entry {
                    let rt = rt.clone();
                    let win = win.clone();
                    glib::spawn_future_local(async move {
                        if let Some(new_name) = crate::ui::dialogs::show_rename_dialog(Some(&win), &e.name).await {
                            let dst = e.path.parent()
                                .unwrap_or(std::path::Path::new("/"))
                                .join(&new_name);
                            rt.spawn(async move {
                                if let Err(err) = crate::fs::ops::rename(&e.path, &dst).await {
                                    tracing::warn!("Rename failed: {}", err);
                                }
                            });
                        }
                    });
                }
                return glib::Propagation::Stop;
            }

            // Delete — trash; Shift+Delete — delete permanently
            gdk4::Key::Delete if !ctrl && !alt && (no_mods || shift) => {
                let permanent = shift;
                let entry = state.borrow().selected_entry.clone();
                if let Some(e) = entry {
                    let rt = rt.clone();
                    let win = win.clone().upcast::<gtk4::Widget>();
                    glib::spawn_future_local(async move {
                        if crate::ui::dialogs::confirm_delete(&win, &e.name, permanent).await {
                            rt.spawn(async move {
                                let result = if permanent {
                                    crate::fs::ops::delete_permanently(&e.path).await
                                } else {
                                    crate::fs::ops::trash(&e.path).await
                                };
                                if let Err(err) = result {
                                    tracing::warn!("Delete failed: {}", err);
                                }
                            });
                        }
                    });
                }
                return glib::Propagation::Stop;
            }

            // Enter — open selected
            gdk4::Key::Return | gdk4::Key::KP_Enter if no_mods => {
                let entry = state.borrow().selected_entry.clone();
                if let Some(e) = entry {
                    if e.is_dir {
                        let path = e.path.clone();
                        state.borrow_mut().navigate(path.clone());
                        super::miller::load_column(miller_state_ref.clone(), state.clone(), rt.clone(), path, 0);
                    } else {
                        crate::fs::ops::open_default(&e.path);
                    }
                }
                return glib::Propagation::Stop;
            }

            _ => {}
        }
        glib::Propagation::Proceed
    });
    window.add_controller(controller);
}
```

- [ ] **Step 3: Verify it compiles**

```bash
cargo check 2>&1 | grep "error" | head -20
```

Expected: no errors.

- [ ] **Step 4: Build release**

```bash
cargo build 2>&1 | tail -5
```

Expected: `Finished` with no errors.

- [ ] **Step 5: Commit**

```bash
git add src/ui/window.rs
git commit -m "feat: extend key controller with F2/Delete/F5/Alt-nav/Ctrl-L/C/X/V/Enter shortcuts"
```

---

## Task 7: Manual verification

- [ ] **Step 1: Run the app**

```bash
cargo run 2>&1 &
```

- [ ] **Step 2: Test per-file context menu**

Right-click any file. Verify:
- Menu shows all sections: Open, Open in Terminal, Cut/Copy/Copy Path, Rename, Move to Trash/Delete Permanently, Compress…
- Right-click a `.zip` file: shows "Extract Here" instead of "Compress…"
- Accelerator hints visible next to menu items

- [ ] **Step 3: Test file actions**

- Click "Open" on a text file → opens in default app
- Click "Open in Terminal" → terminal opens in file's parent dir
- Click "Rename" → dialog opens, rename works
- Click "Move to Trash" → confirmation, file disappears
- Click "Compress…" on a file → `.zip` appears in same dir
- Click "Extract Here" on a `.zip` → contents extracted to same dir

- [ ] **Step 4: Test clipboard flow**

- Right-click file → Copy
- Navigate to another dir
- Right-click empty space → Paste → file appears
- Right-click file → Cut → navigate → Paste → file moves

- [ ] **Step 5: Test background menu**

- Right-click empty space in column → "New Folder" + "Paste" (greyed if no clipboard)
- "New Folder" → dialog → folder created

- [ ] **Step 6: Test all keyboard shortcuts**

| Key | Expected |
|-----|----------|
| `F5` | Column reloads |
| `Alt+Left` | Navigate back |
| `Alt+Right` | Navigate forward |
| `Alt+Up` | Navigate to parent |
| `Ctrl+L` | Address bar focused, text selected |
| Click file, `F2` | Rename dialog opens |
| Click file, `Delete` | Trash confirmation |
| Click file, `Shift+Delete` | Permanent delete confirmation |
| Click file, `Ctrl+C` then `Ctrl+V` | File copied |
| Click file, `Ctrl+X` then `Ctrl+V` | File moved |
| Click file, `Enter` | File opens / dir navigates |
| `Ctrl+H` | Hidden files toggled (existing) |

- [ ] **Step 7: Final commit**

```bash
git add -p  # review any leftover changes
git commit -m "chore: verify context menu and shortcuts complete"
```

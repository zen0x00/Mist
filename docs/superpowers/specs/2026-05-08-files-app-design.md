# Files App — Design Spec
Date: 2026-05-08

## Overview

A Rust + GTK4 file manager for Linux (Hyprland/Wayland) with glassmorphism UI. Miller columns navigation, named sidebar, inline file previews. Full file operations. Real compositor transparency via Hyprland blur rules.

## Stack

- **Language:** Rust (edition 2021)
- **UI toolkit:** gtk4-rs + libadwaita
- **Async:** tokio (file ops, search, watcher)
- **Key crates:** `notify` (inotify), `trash` (XDG trash), `compress-tools` (archives), `poppler-glib` (PDF preview), `tracing` (logging)

## Layout

```
┌─────────────────────────────────────────────────────┐
│ [←][→]  Home / Documents / Work        [Search…]    │  ← toolbar
├──────────┬──────────────────────────────────────────┤
│ Bookmarks│  Col 1        │  Col 2       │  Preview   │
│ ─────── │  📁 Documents ▶│  📄 report   │  [image /  │
│ 🏠 Home  │  📁 Downloads  │  📄 notes    │   text /   │
│ ⭐ Starred│  📁 Music      │  🖼️ photo    │   PDF /    │
│ ─────── │               │  📁 Archive  │   metadata]│
│ PLACES  │               │              │            │
│ Desktop  │               │              │            │
│ ─────── │               │              │            │
│ DEVICES  │               │              │            │
│ 💾 USB   │               │              │            │
└──────────┴───────────────┴──────────────┴────────────┘
│ [status bar: op progress / selection count]          │
```

## Crate Structure

```
src/
├── main.rs              # GtkApplication init, RGBA visual setup
├── app.rs               # AppState, history stack, signal wiring
├── ui/
│   ├── window.rs        # AdwApplicationWindow, compositor transparency
│   ├── sidebar.rs       # Bookmarks / Places / Devices sections
│   ├── toolbar.rs       # Back/forward, breadcrumb, search
│   ├── miller/
│   │   ├── mod.rs       # MillerColumns: HBox in ScrolledWindow, column lifecycle
│   │   ├── column.rs    # Single dir column: GtkListBox + FileRow items
│   │   └── preview.rs   # Preview pane: image / text / PDF / metadata fallback
│   └── dialogs.rs       # Rename, new folder, delete confirm, bulk rename, properties
├── fs/
│   ├── mod.rs
│   ├── watcher.rs       # notify-rs inotify → live column refresh
│   ├── ops.rs           # copy/move/delete/rename/trash (async, progress channel)
│   ├── search.rs        # Async recursive search, results as flat column
│   └── archives.rs      # zip/tar virtual directory browse + extract
├── bookmarks.rs         # XDG bookmarks (~/.config/gtk-3.0/bookmarks)
└── style/
    └── glass.css        # Glass panel CSS
data/
└── app.desktop
Cargo.toml
```

## Miller Columns

- `MillerColumns`: `GtkScrolledWindow` wrapping an `HBox`, columns added/removed at right
- Each `Column`: fixed 220px wide, `GtkListBox`, populated async from tokio threadpool
- Select dir → append column N+1, truncate past N+1
- Select file → replace N+1 with `PreviewPane`
- Columns left of selection remain visible (path context)
- Horizontal scroll as depth grows

## Sidebar

Sections (with headers):
- **Bookmarks** — XDG `~/.config/gtk-3.0/bookmarks`, drag-to-add, right-click remove
- **Places** — Home, Desktop, Downloads (hardcoded XDG dirs)
- **Devices** — GVfs mounts via `GVolumeMonitor`, auto-updates on mount/unmount

Clicking any entry navigates to that root path (pushes to history stack, miller columns reset to that root).

## Toolbar

- **Back/Forward:** `Vec<PathBuf>` history in `AppState`
- **Breadcrumb:** Clickable path segments; clicking segment N navigates to that depth in miller columns
- **Search:** Async recursive search via tokio; results shown as flat single column. Escape restores previous miller state.

## Preview Pane

Rightmost column, shown when a file is selected:

| File type | Renderer |
|-----------|----------|
| Image (png/jpg/webp/svg/gif) | `GtkPicture` |
| Text / code / markdown | `GtkTextView` read-only, monospace (cap: 2MB — larger files show metadata only) |
| PDF | `poppler-glib` → page 1 pixbuf → `GtkPicture` |
| Everything else | Metadata card: name, size, MIME type, modified date |

## File Operations

All ops async on tokio threadpool. Progress reported via `glib::MainContext::channel` to UI status bar.

| Operation | Implementation |
|-----------|---------------|
| Copy / Move | `tokio::fs` with progress callbacks |
| Delete | Move to XDG trash via `trash` crate |
| Permanent delete | `tokio::fs::remove_file` / `remove_dir_all` after confirm dialog |
| Rename | In-place inline edit in column row |
| New folder | Inline edit at top of column |
| Bulk rename | Dialog: two-column table (original → new), regex/pattern, preview before apply |
| Archives | Read-only browse as virtual dir; extract via right-click dialog |

Conflict resolution: skip / replace / rename (auto-suffix) — dialog on conflict.

## Glassmorphism & Theme

**Compositor transparency:**
- Window CSS: `window { background: transparent; }` — GTK4 Wayland surface becomes alpha
- Hyprland blur rule: `windowrule = blur, class:files-app`
- GTK CSS panels use low-alpha backgrounds; compositor renders blur through them

**CSS approach** (`glass.css`):
```css
.glass-panel {
  background: alpha(@window_bg_color, 0.12);
  border: 1px solid alpha(@window_fg_color, 0.10);
  box-shadow: 0 8px 32px alpha(black, 0.3),
              inset 0 1px 0 alpha(white, 0.08);
}
.glass-panel.selected {
  background: alpha(@accent_color, 0.25);
  border-color: alpha(@accent_color, 0.4);
}
.sidebar {
  background: alpha(@window_bg_color, 0.18);
}
```

**Theme integration:**
- Colors derived from `@window_bg_color`, `@window_fg_color`, `@accent_color` — adapts to any GTK theme automatically
- `Adw.StyleManager` signal triggers CSS provider reload on dark/light switch

## Error Handling

| Scenario | Behavior |
|----------|----------|
| Permission denied | Inline error row in column (warning icon, not a crash) |
| File op failure | `AdwToast` notification |
| Broken symlink | Shown with warning icon, navigable |
| Search no results | Empty state widget in flat column |
| Archive corrupt | Error shown in preview pane |

All fs errors are `Result`-propagated. No panics. Logged via `tracing`.

## State Flow

```
User action
  → AppState mutation (history, current path, selection)
  → GTK signal emission
  → Widget update

inotify event (notify-rs)
  → tokio channel
  → glib::MainContext::channel
  → Column refresh (preserves selection if path still exists)
```

## Out of Scope

- Tabs / split view (explicitly excluded — unified single view)
- Network shares / SFTP (future via GVfs)
- Thumbnail generation (previews shown inline but no grid thumbnail cache)
- Plugin system

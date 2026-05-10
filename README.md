# Mist

A Rust + GTK4 file manager with Miller columns navigation, glassmorphism UI, and full file operations. Built for Hyprland/Wayland.

## Features

- Miller columns (macOS Finder–style multi-pane navigation)
- Glassmorphism UI (blur handled by compositor)
- Single-click navigation and file preview (image, text, metadata)
- Sidebar with Places, XDG bookmarks, and mounted devices
- Back / forward history navigation
- Recursive case-insensitive search
- File operations: rename, trash, delete, new folder (right-click context menu)
- Bulk rename with pattern/replace
- Zip archive browsing and extraction
- Live column refresh via inotify
- Fully themeable via `~/.config/mist/config.toml`

## Install

```bash
cargo build --release
sudo install -Dm755 target/release/mist /usr/local/bin/mist
sudo install -Dm644 data/app.mist.Mist.desktop /usr/share/applications/app.mist.Mist.desktop
sudo update-desktop-database /usr/share/applications/
```

## Hyprland blur

Add to `~/.config/hypr/hyprland.conf`:

```
windowrulev2 = blur, class:^(app.mist.Mist)$
windowrulev2 = opacity 1.0 1.0, class:^(app.mist.Mist)$
```

## Configuration

Mist writes a default config to `~/.config/mist/config.toml` on first launch. All changes take effect on next launch.

---

### `[ui]` — Layout dimensions

| Key | Default | Description |
|-----|---------|-------------|
| `column_width` | `220` | Width in px of each Miller column. Increase for longer filenames. |
| `preview_width` | `300` | Width in px of the preview pane shown when a file is selected. |
| `sidebar_width` | `180` | Width in px of the left sidebar (Places, Bookmarks, Devices). |

---

### `[theme]` — Glassmorphism

All alpha values are in the range `0.0` (fully transparent) to `1.0` (fully opaque). Lower values = more glass, more blur visible through the surface.

#### Surface backgrounds

| Key | Default | Description |
|-----|---------|-------------|
| `panel_alpha` | `0.12` | Generic glass panel background. Baseline for the glass effect. |
| `sidebar_alpha` | `0.18` | Sidebar background. Slightly more opaque than columns so it reads as a distinct layer. |
| `toolbar_alpha` | `0.14` | Top toolbar (back/forward, breadcrumb, search). |
| `column_alpha` | `0.10` | Each Miller column background. Lower = more transparent, more blur bleeds through. |
| `preview_alpha` | `0.08` | Preview pane background. Lightest surface to let previewed content stand out. |
| `status_bar_alpha` | `0.16` | Bottom status bar. |

#### Interactive states

| Key | Default | Description |
|-----|---------|-------------|
| `border_alpha` | `0.08` | Divider lines between panels and columns. Subtle at low values. |
| `row_hover_alpha` | `0.07` | Highlight applied to a row on mouse hover. |
| `accent_alpha` | `0.25` | Accent color overlay on the selected/active row. Uses your system accent color. |
| `shadow_alpha` | `0.30` | Drop shadow depth behind panels. Higher = more depth, less flat. |

#### Shape

| Key | Default | Description |
|-----|---------|-------------|
| `border_radius` | `6` | Corner radius in px applied to rows and panels. `0` = sharp corners, `12`+ = pill-shaped rows. |

---

## Example config

```toml
# ~/.config/mist/config.toml

[ui]
# Width of each miller column in pixels.
# Increase if your filenames are long.
column_width  = 220

# Width of the preview pane in pixels.
# The preview shows image thumbnails, text content, or file metadata.
preview_width = 300

# Width of the left sidebar in pixels.
# Contains Places (Home, Desktop, Downloads, Documents),
# XDG bookmarks, and mounted devices.
sidebar_width = 180


[theme]
# ── Surface backgrounds ────────────────────────────────────────────────────────
#
# Each surface has its own alpha so you can layer glass effects.
# All values are 0.0 (invisible) → 1.0 (fully opaque).
# For strong glassmorphism, keep all values below 0.25.

# Generic glass panel.
panel_alpha = 0.12

# Sidebar — slightly more opaque so it reads as a separate layer.
sidebar_alpha = 0.18

# Top toolbar (back/forward buttons, breadcrumb path, search box).
toolbar_alpha = 0.14

# Each Miller column. Lower values let the blur behind show through more.
column_alpha = 0.10

# Preview pane — lightest surface so file content stands out.
preview_alpha = 0.08

# Bottom status bar strip.
status_bar_alpha = 0.16


# ── Interactive states ─────────────────────────────────────────────────────────

# Divider lines between panels and columns.
# Very low values (0.05–0.10) give a barely-there frosted separation.
border_alpha = 0.08

# Row highlight on mouse hover.
# Subtle values (0.05–0.10) avoid distracting from the glass look.
row_hover_alpha = 0.07

# Selected row accent overlay. Uses your system accent color (from GNOME/Adwaita).
# 0.20–0.35 is a good range — enough to see selection without overpowering the glass.
accent_alpha = 0.25

# Drop shadow depth rendered behind panels.
# Higher values (0.4–0.6) add perceived depth. Lower for a flatter look.
shadow_alpha = 0.30


# ── Shape ─────────────────────────────────────────────────────────────────────

# Corner radius in pixels applied to rows and panels.
# 0  = sharp, flat, no rounding
# 6  = default, subtle softening
# 12 = rounder, modern card look
# 20 = pill-shaped rows
border_radius = 6
```

---

## Tech stack

- **Rust 2021**, gtk4-rs 0.9, libadwaita 0.7
- **Async:** tokio 1.x + async-channel (bridges tokio tasks → glib main loop)
- **FS events:** notify 6.x (inotify)
- **Archives:** zip 2.x
- **Trash:** trash 5.x

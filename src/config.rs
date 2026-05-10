use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(default)]
pub struct Config {
    pub ui: UiConfig,
    pub theme: ThemeConfig,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub column_width: u32,
    pub preview_width: u32,
    pub sidebar_width: u32,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    /// Background alpha for generic glass panels (0.0–1.0)
    pub panel_alpha: f32,
    pub sidebar_alpha: f32,
    pub toolbar_alpha: f32,
    pub column_alpha: f32,
    pub preview_alpha: f32,
    pub status_bar_alpha: f32,
    /// Divider/border alpha
    pub border_alpha: f32,
    /// Row hover highlight alpha
    pub row_hover_alpha: f32,
    /// Selected row accent alpha
    pub accent_alpha: f32,
    /// Drop shadow alpha
    pub shadow_alpha: f32,
    /// Corner radius in px (applies to rows, panels)
    pub border_radius: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { ui: UiConfig::default(), theme: ThemeConfig::default() }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self { column_width: 220, preview_width: 300, sidebar_width: 180 }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            panel_alpha: 0.12,
            sidebar_alpha: 0.18,
            toolbar_alpha: 0.14,
            column_alpha: 0.10,
            preview_alpha: 0.08,
            status_bar_alpha: 0.16,
            border_alpha: 0.08,
            row_hover_alpha: 0.07,
            accent_alpha: 0.25,
            shadow_alpha: 0.30,
            border_radius: 6,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(content) => toml::from_str(&content).unwrap_or_else(|e| {
                tracing::warn!("Config parse error ({}): {}", path.display(), e);
                Config::default()
            }),
            Err(_) => {
                // Write default config on first run
                let _ = write_default_config(&path);
                Config::default()
            }
        }
    }

    /// Generate CSS injected before glass.css.
    /// Uses GTK4 @define-color for theme colors and CSS custom properties for dimensions.
    pub fn generate_css(&self) -> String {
        let t = &self.theme;
        let u = &self.ui;
        format!(
            r#"
/* Mist — generated theme (edit ~/.config/mist/config.toml) */
@define-color mist-panel-bg   alpha(@window_bg_color, {panel});
@define-color mist-sidebar-bg alpha(@window_bg_color, {sidebar});
@define-color mist-toolbar-bg alpha(@window_bg_color, {toolbar});
@define-color mist-column-bg  alpha(@window_bg_color, {column});
@define-color mist-preview-bg alpha(@window_bg_color, {preview});
@define-color mist-status-bg  alpha(@window_bg_color, {status});
@define-color mist-border     alpha(@window_fg_color, {border});
@define-color mist-hover      alpha(@window_fg_color, {hover});
@define-color mist-selected   alpha(@accent_color,    {accent});
@define-color mist-shadow     alpha(black,            {shadow});

* {{
  --mist-border-radius: {radius}px;
  --mist-column-width:  {col_w}px;
  --mist-preview-width: {prev_w}px;
  --mist-sidebar-width: {side_w}px;
}}
"#,
            panel   = t.panel_alpha,
            sidebar = t.sidebar_alpha,
            toolbar = t.toolbar_alpha,
            column  = t.column_alpha,
            preview = t.preview_alpha,
            status  = t.status_bar_alpha,
            border  = t.border_alpha,
            hover   = t.row_hover_alpha,
            accent  = t.accent_alpha,
            shadow  = t.shadow_alpha,
            radius  = t.border_radius,
            col_w   = u.column_width,
            prev_w  = u.preview_width,
            side_w  = u.sidebar_width,
        )
    }
}

fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".config/mist/config.toml")
}

fn write_default_config(path: &PathBuf) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, DEFAULT_CONFIG)
}

const DEFAULT_CONFIG: &str = r#"# Mist configuration — all changes take effect on next launch.
# Full documentation: see README.md or https://github.com/zen0x/mist

[ui]
# Width of each Miller column in pixels.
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

# Selected row accent overlay. Uses your system accent color (from Adwaita).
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
"#;

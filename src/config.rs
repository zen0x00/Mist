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
    /// Use white as tint base instead of the theme's dark window background.
    /// true  → frosted-white glass (like waybar, works on any wallpaper)
    /// false → dark-tinted glass (matches Adwaita dark theme colors)
    pub light_tint: bool,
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
            panel_alpha: 0.06,
            sidebar_alpha: 0.08,
            toolbar_alpha: 0.06,
            column_alpha: 0.04,
            preview_alpha: 0.03,
            status_bar_alpha: 0.08,
            border_alpha: 0.10,
            row_hover_alpha: 0.10,
            accent_alpha: 0.30,
            shadow_alpha: 0.08,
            border_radius: 8,
            light_tint: true,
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
        let tint = if t.light_tint { "white" } else { "@window_bg_color" };
        let border_tint = if t.light_tint { "white" } else { "@window_fg_color" };
        let hover_tint = if t.light_tint { "white" } else { "@window_fg_color" };
        format!(
            r#"
/* Mist — generated theme (edit ~/.config/mist/config.toml) */
@define-color mist-panel-bg   alpha({tint},        {panel});
@define-color mist-sidebar-bg alpha({tint},        {sidebar});
@define-color mist-toolbar-bg alpha({tint},        {toolbar});
@define-color mist-column-bg  alpha({tint},        {column});
@define-color mist-preview-bg alpha({tint},        {preview});
@define-color mist-status-bg  alpha({tint},        {status});
@define-color mist-border     alpha({border_tint}, {border});
@define-color mist-hover      alpha({hover_tint},  {hover});
@define-color mist-selected   alpha(@accent_color, {accent});
@define-color mist-shadow     alpha(black,         {shadow});

* {{
  --mist-border-radius: {radius}px;
  --mist-column-width:  {col_w}px;
  --mist-preview-width: {prev_w}px;
  --mist-sidebar-width: {side_w}px;
}}
"#,
            tint    = tint,
            border_tint = border_tint,
            hover_tint  = hover_tint,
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
# ── Tint ──────────────────────────────────────────────────────────────────────

# true  = frosted-white glass (like waybar — surfaces tint with white,
#          works on any wallpaper, compositor blur shows through)
# false = dark-tinted glass (surfaces tint with the Adwaita dark bg color)
light_tint = true


# ── Surface backgrounds ────────────────────────────────────────────────────────
#
# Each surface has its own alpha so you can layer glass effects.
# All values are 0.0 (invisible) → 1.0 (fully opaque).
#
# Waybar-style glass: keep all values very low (0.03–0.10) and rely on
# Hyprland blur. See hyprland.conf rules in README.

# Generic glass panel.
panel_alpha = 0.06

# Sidebar — slightly more opaque so it reads as a distinct layer.
sidebar_alpha = 0.08

# Top toolbar (back/forward, address bar, search).
toolbar_alpha = 0.06

# Each Miller column. Lower = more transparent, more blur visible.
column_alpha = 0.04

# Preview pane — lightest surface so file content stands out.
preview_alpha = 0.03

# Bottom status bar strip.
status_bar_alpha = 0.08


# ── Interactive states ─────────────────────────────────────────────────────────

# Divider lines between panels and columns.
border_alpha = 0.10

# Row highlight on mouse hover.
row_hover_alpha = 0.10

# Selected row accent overlay. Uses your system accent color.
accent_alpha = 0.30

# Drop shadow. Low values keep the glass feel light and airy.
shadow_alpha = 0.08


# ── Shape ─────────────────────────────────────────────────────────────────────

# Corner radius in pixels.
# 0  = sharp   6  = subtle   12 = modern card   20 = pill rows
border_radius = 8
"#;

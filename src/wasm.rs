//! JavaScript bindings for palettes, gradients, color operations, and theme discovery.

use std::sync::Arc;

use wasm_bindgen::prelude::*;

use crate::color::Color;
use crate::contrast::ContrastLevel;
use crate::gradient::Gradient;
use crate::palette::Palette;
use crate::registry::{Registry, ThemeInfo};
use crate::resolved::ResolvedPalette;

fn to_js_error(err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&err.to_string())
}

/// Parse a WCAG contrast level string into a [`ContrastLevel`] variant.
///
/// | Input string  | Variant                       |
/// |---------------|-------------------------------|
/// | `"aa"`        | [`ContrastLevel::AaNormal`]   |
/// | `"aa-large"`  | [`ContrastLevel::AaLarge`]    |
/// | `"aaa"`       | [`ContrastLevel::AaaNormal`]  |
/// | `"aaa-large"` | [`ContrastLevel::AaaLarge`]   |
pub(crate) fn parse_contrast_level(s: &str) -> Result<ContrastLevel, JsValue> {
    match s {
        "aa" => Ok(ContrastLevel::AaNormal),
        "aa-large" => Ok(ContrastLevel::AaLarge),
        "aaa" => Ok(ContrastLevel::AaaNormal),
        "aaa-large" => Ok(ContrastLevel::AaaLarge),
        _ => Err(JsValue::from_str(&format!("unknown contrast level: {s}"))),
    }
}

fn slots_to_js_map<'a>(slots: impl Iterator<Item = (&'static str, &'a Color)>) -> js_sys::Map {
    let map = js_sys::Map::new();
    for (name, color) in slots {
        let js_color = JsColor::from_color(*color);
        map.set(&JsValue::from_str(name), &js_color.into());
    }
    map
}

/// An 8-bit RGB color exposed to JavaScript.
#[wasm_bindgen]
pub struct JsColor {
    inner: Color,
}

impl JsColor {
    /// Wrap a palette color for JavaScript.
    pub fn from_color(color: Color) -> Self {
        Self { inner: color }
    }

    /// Borrow the underlying Rust color.
    pub fn as_color(&self) -> &Color {
        &self.inner
    }
}

#[wasm_bindgen]
impl JsColor {
    /// Parse a six-digit RGB hex string starting with `#`.
    #[wasm_bindgen(js_name = "fromHex")]
    pub fn from_hex(hex: &str) -> Result<JsColor, JsValue> {
        Color::from_hex(hex)
            .map(|c| Self { inner: c })
            .map_err(to_js_error)
    }

    /// Format the color as uppercase `#RRGGBB`.
    #[wasm_bindgen(js_name = "toHex")]
    pub fn to_hex(&self) -> String {
        String::from(self.inner.to_hex())
    }

    /// Red channel from 0 to 255.
    #[wasm_bindgen(getter)]
    pub fn r(&self) -> u8 {
        self.inner.r
    }

    /// Green channel from 0 to 255.
    #[wasm_bindgen(getter)]
    pub fn g(&self) -> u8 {
        self.inner.g
    }

    /// Blue channel from 0 to 255.
    #[wasm_bindgen(getter)]
    pub fn b(&self) -> u8 {
        self.inner.b
    }

    /// Increase HSL lightness by an absolute amount.
    pub fn lighten(&self, amount: f64) -> JsColor {
        Self {
            inner: self.inner.lighten(amount),
        }
    }

    /// Decrease HSL lightness by an absolute amount.
    pub fn darken(&self, amount: f64) -> JsColor {
        Self {
            inner: self.inner.darken(amount),
        }
    }

    /// Increase HSL saturation by an absolute amount.
    pub fn saturate(&self, amount: f64) -> JsColor {
        Self {
            inner: self.inner.saturate(amount),
        }
    }

    /// Decrease HSL saturation by an absolute amount.
    pub fn desaturate(&self, amount: f64) -> JsColor {
        Self {
            inner: self.inner.desaturate(amount),
        }
    }

    /// Rotate the HSL hue in degrees.
    #[wasm_bindgen(js_name = "rotateHue")]
    pub fn rotate_hue(&self, degrees: f64) -> JsColor {
        Self {
            inner: self.inner.rotate_hue(degrees),
        }
    }

    /// Compute WCAG relative luminance.
    #[wasm_bindgen(js_name = "relativeLuminance")]
    pub fn relative_luminance(&self) -> f64 {
        self.inner.relative_luminance()
    }
}

// ---------------------------------------------------------------------------
// Gradient bindings
// ---------------------------------------------------------------------------

/// A resolved gradient with perceptual interpolation.
#[wasm_bindgen]
pub struct JsGradient {
    inner: Gradient,
}

#[wasm_bindgen]
impl JsGradient {
    /// Interpolate the gradient at position `t` (clamped to \[0, 1\]).
    pub fn at(&self, t: f64) -> String {
        String::from(self.inner.at(t).to_hex())
    }

    /// Sample `n` evenly spaced colors as hex strings.
    pub fn sample(&self, n: usize) -> Vec<String> {
        self.inner
            .sample(n)
            .iter()
            .map(|c| String::from(c.to_hex()))
            .collect()
    }

    /// Emit a CSS `linear-gradient()` expression.
    #[wasm_bindgen(js_name = "toCss")]
    pub fn to_css(&self) -> String {
        String::from(self.inner.to_css())
    }
}

// ---------------------------------------------------------------------------
// Palette bindings
// ---------------------------------------------------------------------------

/// A theme with named color slots, gradients, and export methods.
#[wasm_bindgen]
pub struct JsPalette {
    inner: Palette,
}

/// A palette with concrete colors, inherited syntax styles and resolved gradients.
#[wasm_bindgen]
pub struct JsResolvedPalette {
    inner: ResolvedPalette,
}

/// Generate a `#[wasm_bindgen] impl` block with methods returning `Option<String>`
/// from palette meta fields.
macro_rules! palette_meta_getters {
    ($ty:ident, $($(#[$attr:meta])* $fn_name:ident => $field:ident),+ $(,)?) => {
        #[wasm_bindgen]
        impl $ty {
            $(
                $(#[$attr])*
                pub fn $fn_name(&self) -> Option<String> {
                    self.inner.meta.as_ref().map(|m| m.$field.to_string())
                }
            )+
        }
    };
}

/// Generate a `#[wasm_bindgen] impl` block with methods returning `js_sys::Map`
/// from palette slot group fields.
macro_rules! palette_slot_getters {
    ($ty:ident, $($(#[$attr:meta])* $fn_name:ident => $field:ident),+ $(,)?) => {
        #[wasm_bindgen]
        impl $ty {
            $(
                $(#[$attr])*
                pub fn $fn_name(&self) -> js_sys::Map {
                    slots_to_js_map(self.inner.$field.populated_slots())
                }
            )+
        }
    };
}

palette_meta_getters!(JsPalette,
    /// Display name from the theme metadata, if present.
    name => name,
    /// Preset identifier from the theme metadata, if present.
    #[wasm_bindgen(js_name = "presetId")]
    preset_id => preset_id,
    /// Style from the theme metadata, if present.
    style => style,
);

palette_slot_getters!(JsPalette,
    /// Map populated base slots to colors.
    #[wasm_bindgen(js_name = "baseSlots")]
    base_slots => base,
    /// Map populated semantic slots to colors.
    #[wasm_bindgen(js_name = "semanticSlots")]
    semantic_slots => semantic,
    /// Map populated diff slots to colors.
    #[wasm_bindgen(js_name = "diffSlots")]
    diff_slots => diff,
    /// Map populated surface slots to colors.
    #[wasm_bindgen(js_name = "surfaceSlots")]
    surface_slots => surface,
    /// Map populated typography slots to colors.
    #[wasm_bindgen(js_name = "typographySlots")]
    typography_slots => typography,
    /// Map populated syntax slots to colors.
    #[wasm_bindgen(js_name = "syntaxSlots")]
    syntax_slots => syntax,
    /// Map populated editor slots to colors.
    #[wasm_bindgen(js_name = "editorSlots")]
    editor_slots => editor,
    /// Map populated terminal ANSI slots to colors.
    #[wasm_bindgen(js_name = "terminalAnsiSlots")]
    terminal_slots => terminal,
);

macro_rules! palette_css_exports {
    ($ty:ident) => {
        #[wasm_bindgen]
        impl $ty {
            /// CSS block with `:root` selector, no prefix.
            #[wasm_bindgen(js_name = "toCss")]
            pub fn to_css(&self) -> String {
                self.inner.to_css()
            }

            /// CSS block with a custom selector and optional prefix.
            #[wasm_bindgen(js_name = "toCssScoped")]
            pub fn to_css_scoped(&self, selector: &str, prefix: Option<String>) -> String {
                self.inner.to_css_scoped(selector, prefix.as_deref())
            }
        }
    };
}

palette_css_exports!(JsPalette);
palette_css_exports!(JsResolvedPalette);

#[wasm_bindgen]
impl JsPalette {
    /// Fill missing colors with palette defaults.
    pub fn resolve(&self) -> JsResolvedPalette {
        JsResolvedPalette {
            inner: self.inner.resolve(),
        }
    }

    /// Resolve colors and adjust foregrounds for aa, aa-large, aaa or aaa-large.
    #[wasm_bindgen(js_name = "resolveWithContrast")]
    pub fn resolve_with_contrast(&self, level: &str) -> Result<JsResolvedPalette, JsValue> {
        let level = parse_contrast_level(level)?;
        Ok(JsResolvedPalette {
            inner: self.inner.resolve_with_contrast(level),
        })
    }

    /// Serialize the palette as a JSON snapshot.
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> Result<String, JsValue> {
        self.inner.to_json().map_err(to_js_error)
    }

    /// Whether this palette has a perceptually light background.
    #[wasm_bindgen(js_name = "isLight")]
    pub fn is_light(&self) -> bool {
        let bg = self.inner.base.background.unwrap_or_default();
        bg.is_light()
    }

    /// Look up a named gradient. Returns `None` if no gradient with that name exists.
    pub fn gradient(&self, name: &str) -> Option<JsGradient> {
        let resolved = self.inner.resolve();
        resolved
            .gradient(name)
            .map(|g| JsGradient { inner: g.clone() })
    }

    /// List all gradient names defined in this palette.
    #[wasm_bindgen(js_name = "gradientNames")]
    pub fn gradient_names(&self) -> Vec<String> {
        self.inner
            .gradients
            .iter()
            .map(|(k, _)| k.to_string())
            .collect()
    }

    /// Style modifier slots as a `Map<string, string>` (e.g. `"bold,italic"`).
    #[wasm_bindgen(js_name = "syntaxStyleSlots")]
    pub fn syntax_style_slots(&self) -> js_sys::Map {
        let map = js_sys::Map::new();
        for (name, style) in self.inner.syntax_style.populated_slots() {
            if !style.is_empty() {
                map.set(
                    &JsValue::from_str(name),
                    &JsValue::from_str(style.to_css_value()),
                );
            }
        }
        map
    }
}

fn load_preset_palette(id: &str) -> Result<Palette, JsValue> {
    crate::registry::load_preset(id).map_err(to_js_error)
}

/// Load a built-in palette by ID, throwing on an unknown ID.
#[wasm_bindgen(js_name = "loadPreset")]
pub fn load_preset(id: &str) -> Result<JsPalette, JsValue> {
    load_preset_palette(id).map(|p| JsPalette { inner: p })
}

/// Load a built-in preset by ID, returning `undefined` if not found.
#[wasm_bindgen(js_name = "preset")]
pub fn preset_js(id: &str) -> Option<JsPalette> {
    load_preset_palette(id).ok().map(|p| JsPalette { inner: p })
}

/// Export a built-in preset as CSS custom properties.
#[wasm_bindgen(js_name = "loadPresetCss")]
pub fn load_preset_css(id: &str) -> Result<String, JsValue> {
    load_preset_palette(id).map(|p| p.to_css())
}

/// Export a built-in preset as a JSON snapshot.
#[wasm_bindgen(js_name = "loadPresetJson")]
pub fn load_preset_json(id: &str) -> Result<String, JsValue> {
    let palette = load_preset_palette(id)?;
    palette.to_json().map_err(to_js_error)
}

/// List the IDs of all built-in presets.
#[wasm_bindgen(js_name = "presetIds")]
pub fn preset_ids_js() -> Vec<String> {
    crate::registry::preset_ids()
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

/// Compute the WCAG contrast ratio of two colors.
#[wasm_bindgen(js_name = "contrastRatio")]
pub fn contrast_ratio_js(a: &JsColor, b: &JsColor) -> f64 {
    crate::contrast::contrast_ratio(&a.inner, &b.inner)
}

/// Check contrast against `aa`, `aa-large`, `aaa`, or `aaa-large`.
#[wasm_bindgen(js_name = "meetsContrastLevel")]
pub fn meets_contrast_level_js(fg: &JsColor, bg: &JsColor, level: &str) -> Result<bool, JsValue> {
    let parsed = parse_contrast_level(level)?;
    Ok(crate::contrast::meets_level(&fg.inner, &bg.inner, parsed))
}

/// Blend the foreground over the background at the given opacity.
#[wasm_bindgen(js_name = "blend")]
pub fn blend_js(fg: &JsColor, bg: &JsColor, alpha: f64) -> JsColor {
    JsColor {
        inner: crate::manipulation::blend(fg.inner, bg.inner, alpha),
    }
}

// ---------------------------------------------------------------------------
// Registry wrappers
// ---------------------------------------------------------------------------

/// Theme metadata for a registry entry.
#[wasm_bindgen]
pub struct JsThemeInfo {
    id: Arc<str>,
    name: Arc<str>,
    style: Arc<str>,
    is_light: bool,
}

impl JsThemeInfo {
    fn from_theme_info(info: &ThemeInfo) -> Self {
        Self {
            id: Arc::clone(&info.id),
            name: Arc::clone(&info.name),
            style: Arc::clone(&info.style),
            is_light: info.is_light,
        }
    }
}

/// Generate a `#[wasm_bindgen] impl` block with getter methods returning `String`
/// from `Arc<str>` fields.
macro_rules! arc_str_getters {
    ($ty:ident, $($(#[$attr:meta])* $fn_name:ident => $field:ident),+ $(,)?) => {
        #[wasm_bindgen]
        impl $ty {
            $(
                $(#[$attr])*
                pub fn $fn_name(&self) -> String {
                    self.$field.to_string()
                }
            )+
        }
    };
}

arc_str_getters!(JsThemeInfo,
    /// Identifier accepted by the registry's load method.
    #[wasm_bindgen(getter)]
    id => id,
    /// Theme display name.
    #[wasm_bindgen(getter)]
    name => name,
    /// Theme style used for filtering.
    #[wasm_bindgen(getter)]
    style => style,
);

#[wasm_bindgen]
impl JsThemeInfo {
    /// Whether this theme has a perceptually light background.
    #[wasm_bindgen(js_name = "isLight")]
    pub fn is_light(&self) -> bool {
        self.is_light
    }
}

/// A registry of built-in presets and custom TOML themes.
#[wasm_bindgen]
pub struct JsRegistry {
    inner: Registry,
}

impl Default for JsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl JsRegistry {
    /// Create a registry containing the built-in presets.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Registry::new(),
        }
    }

    /// List metadata for every registered theme.
    pub fn list(&self) -> Vec<JsThemeInfo> {
        self.inner
            .list()
            .map(JsThemeInfo::from_theme_info)
            .collect()
    }

    /// Load a registered theme by ID.
    pub fn load(&self, id: &str) -> Result<JsPalette, JsValue> {
        self.inner
            .load(id)
            .map(|p| JsPalette { inner: p })
            .map_err(to_js_error)
    }

    /// Register a theme from its TOML definition.
    #[wasm_bindgen(js_name = "addToml")]
    pub fn add_toml(&mut self, toml: &str) -> Result<(), JsValue> {
        self.inner.add_toml(toml).map_err(to_js_error)
    }

    /// List themes matching the requested style.
    #[wasm_bindgen(js_name = "byStyle")]
    pub fn by_style(&self, style: &str) -> Vec<JsThemeInfo> {
        self.inner
            .by_style(style)
            .map(JsThemeInfo::from_theme_info)
            .collect()
    }
}

#![cfg(feature = "wasm")]

use palette_core::wasm::{
    JsColor, JsRegistry, blend_js, contrast_ratio_js, load_preset, load_preset_css,
    load_preset_json, meets_contrast_level_js, preset_ids_js,
};

// --- JsGradient ---

const GRADIENT_TOML: &str = r##"
[meta]
name = "Gradient Test Theme"
preset_id = "gradient_test"
schema_version = "1"
style = "dark"
kind = "preset-base"

[base]
background = "#000000"
foreground = "#FFFFFF"

[gradient.brand]
stops = ["#FF0000", "#0000FF"]
"##;

#[test]
fn js_resolved_css_matches_rust_with_and_without_contrast() {
    let theme = GRADIENT_TOML.replace("#FFFFFF", "#111111");
    let mut registry = JsRegistry::new();
    registry.add_toml(&theme).unwrap();
    let js = registry.load("gradient_test").unwrap();
    let manifest = palette_core::manifest::PaletteManifest::from_toml(&theme).unwrap();
    let rust = palette_core::Palette::from_manifest(&manifest).unwrap();
    assert_eq!(js.to_css(), rust.to_css());
    assert_eq!(js.resolve().to_css(), rust.resolve().to_css());
    let adjusted = js.resolve_with_contrast("aa").unwrap();
    let expected = rust.resolve_with_contrast(palette_core::ContrastLevel::AaNormal);
    assert_eq!(
        adjusted.to_css_scoped(".pane", Some("app".into())),
        expected.to_css_scoped(".pane", Some("app"))
    );
}

#[test]
fn js_palette_gradient_returns_some_for_defined() {
    let mut reg = JsRegistry::new();
    reg.add_toml(GRADIENT_TOML).unwrap();
    let palette = reg.load("gradient_test").unwrap();
    let grad = palette.gradient("brand");
    assert!(grad.is_some());

    let grad = grad.unwrap();
    // at(0.0) should be the first stop (red)
    assert_eq!(grad.at(0.0), "#FF0000");
    // at(1.0) should be the last stop (blue)
    assert_eq!(grad.at(1.0), "#0000FF");
    // sample(2) should return endpoints
    let samples = grad.sample(2);
    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0], "#FF0000");
    assert_eq!(samples[1], "#0000FF");
    // to_css() should produce a valid CSS linear-gradient
    let css = grad.to_css();
    assert!(css.starts_with("linear-gradient(in oklab,"));
    assert!(css.ends_with(')'));
}

#[test]
fn js_palette_gradient_returns_none_for_missing() {
    let palette = load_preset("tokyonight").unwrap();
    assert!(palette.gradient("missing").is_none());
}

#[test]
fn js_palette_gradient_names_lists_defined() {
    let mut reg = JsRegistry::new();
    reg.add_toml(GRADIENT_TOML).unwrap();
    let palette = reg.load("gradient_test").unwrap();
    let names = palette.gradient_names();
    assert_eq!(names.len(), 1);
    assert!(names.contains(&"brand".to_owned()));
}

#[test]
fn js_palette_gradient_names_empty_when_none() {
    let palette = load_preset("tokyonight").unwrap();
    assert!(palette.gradient_names().is_empty());
}

// --- JsColor ---

#[test]
fn js_color_round_trip() {
    let color = JsColor::from_hex("#1A2B3C").unwrap();
    assert_eq!(color.r(), 0x1A);
    assert_eq!(color.g(), 0x2B);
    assert_eq!(color.b(), 0x3C);
    assert_eq!(color.to_hex(), "#1A2B3C");
}

#[test]
fn js_color_invalid_hex_delegates_to_color() {
    // JsValue errors can't be tested on native target.
    // Verify the underlying Color rejects bad input.
    use palette_core::color::Color;
    assert!(Color::from_hex("not-a-color").is_err());
}

#[test]
fn js_color_lighten_increases_lightness() {
    let dark = JsColor::from_hex("#333333").unwrap();
    let lighter = dark.lighten(0.2);
    assert!(lighter.r() > dark.r());
}

#[test]
fn js_color_darken_decreases_lightness() {
    let light = JsColor::from_hex("#CCCCCC").unwrap();
    let darker = light.darken(0.2);
    assert!(darker.r() < light.r());
}

#[test]
fn js_color_saturate_and_desaturate() {
    let color = JsColor::from_hex("#884444").unwrap();
    let saturated = color.saturate(0.3);
    let desaturated = color.desaturate(0.3);
    assert!(saturated.r() > desaturated.r());
}

#[test]
fn js_color_rotate_hue() {
    let color = JsColor::from_hex("#FF0000").unwrap();
    let rotated = color.rotate_hue(120.0);
    assert!(rotated.g() > rotated.r());
}

#[test]
fn js_color_relative_luminance_black() {
    let black = JsColor::from_hex("#000000").unwrap();
    assert!((black.relative_luminance()).abs() < f64::EPSILON);
}

#[test]
fn js_color_relative_luminance_white() {
    let white = JsColor::from_hex("#FFFFFF").unwrap();
    assert!((white.relative_luminance() - 1.0).abs() < 0.001);
}

// --- contrast level parsing (tested through meets_contrast_level_js) ---

#[test]
fn contrast_level_strings_accepted() {
    let black = JsColor::from_hex("#000000").unwrap();
    let white = JsColor::from_hex("#FFFFFF").unwrap();
    // All four level strings should parse without error on a high-contrast pair.
    assert!(meets_contrast_level_js(&black, &white, "aa").unwrap());
    assert!(meets_contrast_level_js(&black, &white, "aa-large").unwrap());
    assert!(meets_contrast_level_js(&black, &white, "aaa").unwrap());
    assert!(meets_contrast_level_js(&black, &white, "aaa-large").unwrap());
}

#[test]
#[cfg(target_arch = "wasm32")]
fn contrast_level_unknown_string_returns_err() {
    let black = JsColor::from_hex("#000000").unwrap();
    let white = JsColor::from_hex("#FFFFFF").unwrap();
    assert!(meets_contrast_level_js(&black, &white, "unknown").is_err());
}

// --- Preset loading ---

#[test]
fn load_preset_tokyonight() {
    let palette = load_preset("tokyonight").unwrap();
    assert_eq!(palette.name(), Some("TokyoNight (Night)".to_owned()));
}

#[test]
fn load_preset_unknown_delegates_to_registry() {
    // JsValue errors can't be tested on native target.
    use palette_core::registry;
    assert!(registry::load_preset("nonexistent").is_err());
}

#[test]
fn load_preset_css_wraps_in_root() {
    let css = load_preset_css("tokyonight").unwrap();
    assert!(css.starts_with(":root {\n"));
    assert!(css.contains("--bg:"));
}

#[test]
fn load_preset_json_contains_background() {
    let json = load_preset_json("tokyonight").unwrap();
    assert!(json.contains("background"));
}

#[test]
fn preset_ids_non_empty_and_contains_tokyonight() {
    let ids = preset_ids_js();
    assert!(!ids.is_empty());
    assert!(ids.contains(&"tokyonight".to_owned()));
}

// --- Contrast ---

#[test]
fn contrast_ratio_black_white() {
    let black = JsColor::from_hex("#000000").unwrap();
    let white = JsColor::from_hex("#FFFFFF").unwrap();
    let ratio = contrast_ratio_js(&black, &white);
    assert!((ratio - 21.0).abs() < 0.1);
}

#[test]
fn meets_contrast_level_high_contrast() {
    let black = JsColor::from_hex("#000000").unwrap();
    let white = JsColor::from_hex("#FFFFFF").unwrap();
    assert!(meets_contrast_level_js(&black, &white, "aaa").unwrap());
}

#[test]
fn meets_contrast_level_low_contrast() {
    let a = JsColor::from_hex("#777777").unwrap();
    let b = JsColor::from_hex("#888888").unwrap();
    assert!(!meets_contrast_level_js(&a, &b, "aa").unwrap());
}

// --- Blend ---

#[test]
fn blend_half_alpha() {
    let red = JsColor::from_hex("#FF0000").unwrap();
    let blue = JsColor::from_hex("#0000FF").unwrap();
    let blended = blend_js(&red, &blue, 0.5);
    assert!(blended.r() > 100);
    assert!(blended.b() > 100);
    assert!(blended.g() < 10);
}

// --- JsRegistry ---

const CUSTOM_TOML: &str = r##"
[meta]
name = "Custom Wasm Theme"
preset_id = "custom_wasm"
schema_version = "1"
style = "dark"
kind = "preset-base"

[base]
background = "#1a1b2a"
foreground = "#c0caf5"
"##;

#[test]
fn js_registry_new_lists_builtins() {
    let reg = JsRegistry::new();
    let list = reg.list();
    assert_eq!(list.len(), palette_core::preset_ids().len());
}

#[test]
fn js_registry_load_tokyonight() {
    let reg = JsRegistry::new();
    let palette = reg.load("tokyonight").unwrap();
    assert_eq!(palette.name(), Some("TokyoNight (Night)".to_owned()));
}

#[test]
fn js_registry_add_toml_grows_list() {
    let mut reg = JsRegistry::new();
    reg.add_toml(CUSTOM_TOML).unwrap();
    assert_eq!(reg.list().len(), palette_core::preset_ids().len() + 1);

    let last = reg.list().into_iter().last().unwrap();
    assert_eq!(last.id(), "custom_wasm");
    assert_eq!(last.name(), "Custom Wasm Theme");
    assert_eq!(last.style(), "dark");
}

#[test]
fn js_registry_by_style_filters() {
    let reg = JsRegistry::new();
    let dark = reg.by_style("dark");
    assert!(!dark.is_empty());
    assert!(dark.iter().all(|t| t.style() == "dark"));
}

#[test]
fn js_registry_by_style_nonexistent_returns_empty() {
    let reg = JsRegistry::new();
    assert!(reg.by_style("nonexistent").is_empty());
}

// --- is_light ---

#[test]
fn js_palette_is_light_matches_resolved() {
    // Dark preset
    let dark = load_preset("tokyonight").unwrap();
    assert!(!dark.is_light());

    // Light preset
    let light = load_preset("github_light").unwrap();
    assert!(light.is_light());
}

#[test]
fn js_theme_info_is_light() {
    let reg = JsRegistry::new();
    let list = reg.list();

    let tokyonight = list.iter().find(|t| t.id() == "tokyonight").unwrap();
    assert!(!tokyonight.is_light());

    let github_light = list.iter().find(|t| t.id() == "github_light").unwrap();
    assert!(github_light.is_light());
}

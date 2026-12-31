use std::io::Write;
use std::sync::Arc;

use palette_core::color::Color;
use palette_core::error::PaletteError;
use palette_core::registry::{load_preset, load_preset_file, preset_ids};
use palette_core::{Registry, ThemeInfo};

#[test]
fn all_presets_load_with_background() {
    for id in preset_ids() {
        let palette = load_preset(id).unwrap_or_else(|e| panic!("preset {id} failed: {e}"));
        assert!(
            palette.base.background.is_some(),
            "preset {id} missing base.background"
        );
    }
}

#[test]
fn variant_inherits_parent_colors() {
    let storm = load_preset("tokyonight_storm").unwrap();

    assert_eq!(
        storm.base.background,
        Some(Color::from_hex("#24283b").unwrap()),
        "storm should use its own background"
    );
    assert_eq!(
        storm.semantic.success,
        Some(Color::from_hex("#73daca").unwrap()),
        "storm should inherit success from tokyonight base"
    );
}

#[test]
fn unknown_preset_returns_error() {
    let result = load_preset("nonexistent");
    assert!(matches!(result, Err(PaletteError::UnknownPreset(_))));
}

#[test]
fn load_preset_returns_palette_for_builtin() {
    let palette = load_preset("tokyonight").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#1a1b2a").unwrap()),
    );
}

#[test]
fn load_preset_resolves_inheritance() {
    let storm = load_preset("tokyonight_storm").unwrap();
    assert_eq!(
        storm.base.background,
        Some(Color::from_hex("#24283b").unwrap()),
        "variant uses its own background"
    );
    assert_eq!(
        storm.semantic.success,
        Some(Color::from_hex("#73daca").unwrap()),
        "variant inherits from parent"
    );
}

#[test]
fn preset_ids_list_is_complete() {
    assert_eq!(preset_ids().len(), 34);
}

const MINIMAL_TOML: &str = r##"
[meta]
name = "Test Theme"
preset_id = "test_theme"
schema_version = "1"
style = "dark"
kind = "preset-base"

[base]
background = "#1a1b2a"
foreground = "#c0caf5"
"##;

const BASE_TOML: &str = r##"
[meta]
name = "Sibling Base"
preset_id = "sibling_base"
schema_version = "1"
style = "dark"
kind = "preset-base"

[base]
background = "#111111"
foreground = "#eeeeee"

[semantic]
success = "#00ff00"
"##;

const VARIANT_SIBLING_TOML: &str = r##"
[meta]
name = "Sibling Variant"
preset_id = "sibling_variant"
schema_version = "1"
style = "dark"
kind = "preset-variant"
inherits = "sibling_base"

[base]
background = "#222222"
"##;

const VARIANT_EMBEDDED_TOML: &str = r##"
[meta]
name = "Embedded Variant"
preset_id = "embedded_variant"
schema_version = "1"
style = "night"
kind = "preset-variant"
inherits = "tokyonight"

[base]
background = "#333333"
"##;

const VARIANT_MISSING_PARENT_TOML: &str = r##"
[meta]
name = "Orphan Variant"
preset_id = "orphan"
schema_version = "1"
style = "dark"
kind = "preset-variant"
inherits = "no_such_preset"

[base]
background = "#000000"
"##;

#[cfg(test)]
fn write_temp_file(dir: &tempfile::TempDir, name: &str, content: &str) -> std::path::PathBuf {
    let path = dir.path().join(name);
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(content.as_bytes()).unwrap();
    path
}

#[test]
fn file_preset_loads_from_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "test_theme.toml", MINIMAL_TOML);

    let palette = load_preset_file(&path).unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#1a1b2a").unwrap()),
    );
}

#[test]
fn file_preset_inherits_from_sibling() {
    let dir = tempfile::tempdir().unwrap();
    write_temp_file(&dir, "sibling_base.toml", BASE_TOML);
    let variant_path = write_temp_file(&dir, "sibling_variant.toml", VARIANT_SIBLING_TOML);

    let palette = load_preset_file(&variant_path).unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#222222").unwrap()),
        "variant overrides base background"
    );
    assert_eq!(
        palette.base.foreground,
        Some(Color::from_hex("#eeeeee").unwrap()),
        "variant inherits foreground from sibling base"
    );
    assert_eq!(
        palette.semantic.success,
        Some(Color::from_hex("#00ff00").unwrap()),
        "variant inherits semantic.success from sibling base"
    );
}

#[test]
fn file_preset_prefers_sibling_over_builtin_with_same_id() {
    let dir = tempfile::tempdir().unwrap();
    write_temp_file(&dir, "tokyonight.toml", BASE_TOML);
    let child = write_temp_file(&dir, "child.toml", VARIANT_EMBEDDED_TOML);
    let palette = load_preset_file(&child).unwrap();
    assert_eq!(
        palette.semantic.success,
        Some(Color::from_hex("#00ff00").unwrap())
    );
}

#[test]
fn file_preset_inherits_from_embedded() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "embedded_variant.toml", VARIANT_EMBEDDED_TOML);

    let palette = load_preset_file(&path).unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#333333").unwrap()),
        "variant uses its own background"
    );
    assert_eq!(
        palette.semantic.success,
        Some(Color::from_hex("#73daca").unwrap()),
        "variant inherits success from embedded tokyonight"
    );
}

#[test]
fn file_preset_missing_file_returns_error() {
    let result = load_preset_file(std::path::Path::new("/tmp/does_not_exist.toml"));
    assert!(matches!(result, Err(PaletteError::Io { .. })));
}

#[test]
fn file_preset_missing_parent_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "orphan.toml", VARIANT_MISSING_PARENT_TOML);

    let result = load_preset_file(&path);
    assert!(matches!(result, Err(PaletteError::UnknownPreset(_))));
}

// ---------------------------------------------------------------------------
// Registry tests
// ---------------------------------------------------------------------------

#[test]
fn registry_lists_all_builtins() {
    let reg = Registry::new();
    let themes: Vec<_> = reg.list().collect();
    assert_eq!(themes.len(), preset_ids().len());
    for info in themes {
        assert!(!info.id.is_empty());
        assert!(!info.name.is_empty());
        assert!(!info.style.is_empty());
    }
}

#[test]
fn registry_load_builtin() {
    let reg = Registry::new();
    let palette = reg.load("tokyonight").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#1a1b2a").unwrap()),
    );
}

#[test]
fn registry_load_unknown_returns_error() {
    let reg = Registry::new();
    let result = reg.load("nonexistent");
    assert!(matches!(result, Err(PaletteError::UnknownPreset(_))));
}

#[test]
fn registry_add_file_custom_theme() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "test_theme.toml", MINIMAL_TOML);

    let mut reg = Registry::new();
    reg.add_file(&path).unwrap();

    assert_eq!(reg.list().count(), preset_ids().len() + 1);

    let last = reg.list().last().unwrap();
    assert_eq!(last.id.as_ref(), "test_theme");
    assert_eq!(last.name.as_ref(), "Test Theme");
    assert_eq!(last.style.as_ref(), "dark");

    let palette = reg.load("test_theme").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#1a1b2a").unwrap()),
    );
}

#[test]
fn registry_add_file_with_builtin_inheritance() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "embedded_variant.toml", VARIANT_EMBEDDED_TOML);

    let mut reg = Registry::new();
    reg.add_file(&path).unwrap();

    let palette = reg.load("embedded_variant").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#333333").unwrap()),
        "custom variant uses its own background"
    );
    assert_eq!(
        palette.semantic.success,
        Some(Color::from_hex("#73daca").unwrap()),
        "custom variant inherits success from builtin tokyonight"
    );
}

#[test]
fn registry_add_file_with_custom_inheritance() {
    let dir = tempfile::tempdir().unwrap();
    let base_path = write_temp_file(&dir, "sibling_base.toml", BASE_TOML);
    let variant_path = write_temp_file(&dir, "sibling_variant.toml", VARIANT_SIBLING_TOML);

    let mut reg = Registry::new();
    reg.add_file(&base_path).unwrap();
    reg.add_file(&variant_path).unwrap();

    let palette = reg.load("sibling_variant").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#222222").unwrap()),
        "variant overrides background"
    );
    assert_eq!(
        palette.base.foreground,
        Some(Color::from_hex("#eeeeee").unwrap()),
        "variant inherits foreground from custom parent"
    );
    assert_eq!(
        palette.semantic.success,
        Some(Color::from_hex("#00ff00").unwrap()),
        "variant inherits success from custom parent"
    );
}

#[test]
fn registry_add_dir_loads_all_toml_files() {
    let dir = tempfile::tempdir().unwrap();
    write_temp_file(&dir, "test_theme.toml", MINIMAL_TOML);
    write_temp_file(&dir, "sibling_base.toml", BASE_TOML);
    write_temp_file(&dir, "not_toml.txt", "ignore me");

    let mut reg = Registry::new();
    reg.add_dir(dir.path()).unwrap();

    assert_eq!(reg.list().count(), preset_ids().len() + 2);
}

#[test]
fn registry_duplicate_id_replaces_entry() {
    let replacement_toml = r##"
[meta]
name = "Custom Dracula"
preset_id = "dracula"
schema_version = "1"
style = "custom-dark"
kind = "preset-base"

[base]
background = "#aabbcc"
foreground = "#112233"
"##;

    let dir = tempfile::tempdir().unwrap();
    let path = write_temp_file(&dir, "dracula.toml", replacement_toml);

    let mut reg = Registry::new();
    reg.add_file(&path).unwrap();

    assert_eq!(reg.list().count(), preset_ids().len());

    let dracula = reg.list().find(|t| t.id.as_ref() == "dracula").unwrap();
    assert_eq!(dracula.name.as_ref(), "Custom Dracula");
    assert_eq!(dracula.style.as_ref(), "custom-dark");

    let palette = reg.load("dracula").unwrap();
    assert_eq!(
        palette.base.background,
        Some(Color::from_hex("#aabbcc").unwrap()),
    );
}

#[test]
fn registry_by_style_returns_matching_themes() {
    let reg = Registry::new();
    let dark: Vec<_> = reg.by_style("dark").collect();
    assert!(!dark.is_empty());
    assert!(dark.iter().all(|t| t.style.as_ref() == "dark"));
}

#[test]
fn registry_by_style_nonexistent_returns_empty() {
    let reg = Registry::new();
    assert_eq!(reg.by_style("nonexistent").count(), 0);
}

#[test]
fn registry_add_toml_registers_custom_theme() {
    let mut reg = Registry::new();
    reg.add_toml(MINIMAL_TOML).unwrap();
    assert_eq!(reg.list().count(), preset_ids().len() + 1);

    let last = reg.list().last().unwrap();
    assert_eq!(last.id.as_ref(), "test_theme");
}

#[test]
fn registry_builtin_metadata_matches_expected() {
    let reg = Registry::new();
    let tokyonight = reg.list().find(|t| t.id.as_ref() == "tokyonight").unwrap();
    assert_eq!(
        *tokyonight,
        ThemeInfo {
            id: Arc::from("tokyonight"),
            name: Arc::from("TokyoNight (Night)"),
            style: Arc::from("night"),
            is_light: false,
        }
    );
}

// ---------------------------------------------------------------------------
// ThemeInfo.is_light tests (Step 2)
// ---------------------------------------------------------------------------

#[test]
fn theme_info_is_light_matches_resolved_for_all_presets() {
    let reg = Registry::new();
    for id in preset_ids() {
        let palette = load_preset(id).unwrap();
        let resolved_is_light = palette.resolve().is_light();
        let info = reg.list().find(|t| t.id.as_ref() == *id).unwrap();
        assert_eq!(
            info.is_light, resolved_is_light,
            "preset {id}: ThemeInfo.is_light ({}) != ResolvedPalette::is_light() ({})",
            info.is_light, resolved_is_light
        );
    }
}

#[test]
fn theme_info_golden_hour_dusk_is_dark() {
    let reg = Registry::new();
    let info = reg
        .list()
        .find(|t| t.id.as_ref() == "golden_hour_dusk")
        .unwrap();
    assert!(!info.is_light, "golden_hour_dusk should be dark");
}

#[test]
fn theme_info_github_light_is_light() {
    let reg = Registry::new();
    let info = reg
        .list()
        .find(|t| t.id.as_ref() == "github_light")
        .unwrap();
    assert!(info.is_light, "github_light should be light");
}

#[test]
fn theme_info_custom_theme_is_light_computed() {
    let light_toml = r##"
[meta]
name = "Bright Custom"
preset_id = "bright_custom"
schema_version = "1"
style = "light"
kind = "preset-base"

[base]
background = "#f6f8fa"
foreground = "#24292e"
"##;

    let mut reg = Registry::new();
    reg.add_toml(light_toml).unwrap();

    let info = reg
        .list()
        .find(|t| t.id.as_ref() == "bright_custom")
        .unwrap();
    assert!(
        info.is_light,
        "custom theme with light background should be light"
    );
}

#[test]
fn theme_info_custom_inherited_theme_uses_inherited_background() {
    let base_toml = r##"
[meta]
name = "Light Base"
preset_id = "light_base"
schema_version = "1"
style = "light"
kind = "preset-base"

[base]
background = "#f6f8fa"
foreground = "#24292e"
"##;

    let variant_toml = r##"
[meta]
name = "Inherited Light Variant"
preset_id = "inherited_light_variant"
schema_version = "1"
style = "light"
kind = "preset-variant"
inherits = "light_base"

[base]
foreground = "#111111"
"##;

    let mut reg = Registry::new();
    reg.add_toml(base_toml).unwrap();
    reg.add_toml(variant_toml).unwrap();

    let info = reg
        .list()
        .find(|t| t.id.as_ref() == "inherited_light_variant")
        .unwrap();
    assert!(
        info.is_light,
        "custom inherited theme should use inherited light background"
    );
}

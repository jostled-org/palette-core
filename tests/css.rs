use std::collections::HashMap;
use std::sync::Arc;

use palette_core::ContrastLevel;
use palette_core::css::{css_name, to_css_custom_properties};
use palette_core::manifest::PaletteManifest;
use palette_core::palette::Palette;

mod common;

fn partial_theme() -> Palette {
    let manifest = PaletteManifest::from_toml(
        r##"
[base]
background = "#101820"
foreground = "#303840"
[semantic]
info = "#4FB3D9"
[syntax_style]
keywords = "bold,italic"
[gradient.sky]
space = "oklch"
stops = ["#101820", "semantic.info"]
[gradient.dawn]
stops = ["base.foreground", "surface.menu"]
"##,
    )
    .unwrap();
    Palette::from_manifest(&manifest).unwrap()
}

#[test]
fn partial_css_resolves_gradient_stops_without_filling_color_or_style_slots() {
    let palette = partial_theme();
    let declarations = to_css_custom_properties(&palette, Some("app"));
    assert_eq!(
        declarations,
        concat!(
            "  --app-bg: #101820;\n",
            "  --app-fg: #303840;\n",
            "  --app-info: #4FB3D9;\n",
            "  --app-syn-keyword-style: bold italic;\n",
            "  --app-gradient-dawn: linear-gradient(in oklab, #303840, #1E1E32);\n",
            "  --app-gradient-sky: linear-gradient(in oklch, #101820, #4FB3D9);\n",
        )
    );
    assert_eq!(
        palette.to_css_scoped(".pane", Some("app")),
        format!(".pane {{\n{declarations}}}\n")
    );
}

#[test]
fn css_escapes_gradient_names_as_property_suffixes() {
    let manifest = PaletteManifest::from_toml(
        r##"
[base]
[gradient."night sky; x}\n\\a"]
stops = ["#000000", "#FFFFFF"]
"##,
    )
    .unwrap();
    let palette = Palette::from_manifest(&manifest).unwrap();
    let expected = r"  --gradient-night\20 sky\3B \20 x\7D \A \5C a: linear-gradient(in oklab, #000000, #FFFFFF);";
    assert_eq!(palette.to_css(), format!(":root {{\n{expected}\n}}\n"));
    assert!(
        palette
            .resolve()
            .to_css()
            .lines()
            .any(|line| line == expected)
    );
}

#[test]
fn resolved_css_preserves_adjusted_colors_inherited_styles_and_stored_gradients() {
    let resolved = partial_theme().resolve_with_contrast(ContrastLevel::AaNormal);
    let css = resolved.to_css();
    assert!(css.starts_with(":root {\n"));
    assert!(css.ends_with("}\n"));
    assert_eq!(css.matches(": #").count(), 110);
    assert!(css.contains("  --fg: #8495A3;"));
    assert!(css.contains("  --ui-menu: #1E1E32;"));
    assert!(css.contains("  --syn-keyword-ctrl-style: bold italic;"));
    assert!(!css.contains("-style: normal;"));
    for (name, gradient) in resolved.gradients() {
        assert!(css.contains(&format!("  --gradient-{name}: {};", gradient.to_css())));
    }
}

#[test]
fn resolved_scoped_css_uses_custom_fallback_and_prefix_for_every_property() {
    let mut fallback = Palette::default();
    fallback.surface.menu = fallback.base.background;
    let resolved = partial_theme().resolve_with(&fallback);
    let css = resolved.to_css_scoped(".pane", Some("app"));
    assert!(css.starts_with(".pane {\n"));
    assert!(css.contains(&format!("  --app-ui-menu: {};", resolved.surface.menu)));
    assert!(css.contains(&format!(
        "  --app-gradient-dawn: linear-gradient(in oklab, #303840, {});",
        resolved.surface.menu
    )));
    assert_eq!(
        css,
        resolved
            .to_css()
            .replace(":root", ".pane")
            .replace("  --", "  --app-")
    );
}

#[test]
fn to_css_wraps_in_root_selector() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = palette.to_css();

    assert!(
        css.starts_with(":root {\n"),
        "should start with :root {{, got:\n{css}"
    );
    assert!(css.ends_with("}\n"), "should end with }}, got:\n{css}");
    assert!(css.contains("--bg: #"), "should contain variables");
}

#[test]
fn to_css_scoped_uses_custom_selector() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = palette.to_css_scoped("[data-theme=\"dark\"]", None);

    assert!(
        css.starts_with("[data-theme=\"dark\"] {\n"),
        "should use custom selector, got:\n{css}",
    );
}

#[test]
fn to_css_scoped_with_prefix() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = palette.to_css_scoped(":root", Some("app"));

    assert!(
        css.contains("--app-bg: #"),
        "should have prefixed variables, got:\n{css}"
    );
}

#[test]
fn no_prefix_produces_bare_variables() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, None);

    assert!(
        css.contains("--bg: #"),
        "expected bare --bg variable, got:\n{css}",
    );
}

#[test]
fn prefix_prepended_to_all_variables() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, Some("mx"));

    assert!(
        css.contains("--mx-bg: #"),
        "expected prefixed --mx-bg variable, got:\n{css}",
    );

    let var_lines: Vec<&str> = css
        .lines()
        .filter(|l| l.trim_start().starts_with("--"))
        .collect();
    assert!(
        var_lines
            .iter()
            .all(|l| l.trim_start().starts_with("--mx-")),
        "all variables should have --mx- prefix, got:\n{}",
        var_lines.join("\n"),
    );
}

#[test]
fn all_populated_slots_present() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, None);

    let style_count = palette
        .syntax_style
        .populated_slots()
        .filter(|(_, s)| !s.is_empty())
        .count();
    let populated_count = palette.base.populated_slots().count()
        + palette.semantic.populated_slots().count()
        + palette.diff.populated_slots().count()
        + palette.surface.populated_slots().count()
        + palette.typography.populated_slots().count()
        + palette.syntax.populated_slots().count()
        + palette.editor.populated_slots().count()
        + palette.terminal.populated_slots().count()
        + style_count;

    let css_line_count = css.lines().filter(|l| l.contains("--")).count();
    assert_eq!(css_line_count, populated_count);
}

#[test]
fn none_slots_absent() {
    let manifest = common::manifest_with_base(HashMap::from([(
        Arc::from("background"),
        Arc::from("#000000"),
    )]));
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, None);

    assert!(css.contains("--bg:"));
    assert!(!css.contains("--fg"));
    assert!(!css.contains("--success"));
    assert!(!css.contains("--ansi-"));
}

#[test]
fn field_names_map_to_short_css_names() {
    let manifest = common::manifest_with_base(HashMap::from([(
        Arc::from("background_dark"),
        Arc::from("#111111"),
    )]));
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, None);

    assert!(
        css.contains("--bg-dark:"),
        "background_dark should map to --bg-dark, got:\n{css}",
    );
    assert!(
        !css.contains("background_dark"),
        "raw field names should not appear in CSS output"
    );
}

#[test]
fn all_fields_have_explicit_css_names() {
    // Every populated_slots field in every group must have an explicit
    // css_name mapping. This catches new fields added to color_fields!
    // without a corresponding css_name entry.
    let palette = Palette::default();

    let groups: &[(&str, Vec<&str>)] = &[
        (
            "base",
            palette.base.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "semantic",
            palette.semantic.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "diff",
            palette.diff.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "surface",
            palette.surface.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "typography",
            palette
                .typography
                .populated_slots()
                .map(|(n, _)| n)
                .collect(),
        ),
        (
            "syntax",
            palette.syntax.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "editor",
            palette.editor.populated_slots().map(|(n, _)| n).collect(),
        ),
        (
            "terminal",
            palette.terminal.populated_slots().map(|(n, _)| n).collect(),
        ),
    ];

    let mut missing = Vec::new();
    for (section, fields) in groups {
        for field in fields {
            match css_name(section, field) {
                None => missing.push(format!("{section}.{field}")),
                Some(_) => {}
            }
        }
    }

    assert!(
        missing.is_empty(),
        "fields without explicit css_name mapping: {missing:?}",
    );
}

#[test]
fn all_css_names_match_design_spec() {
    let manifest = common::load_preset("tokyonight");
    let palette = Palette::from_manifest(&manifest).unwrap();
    let css = to_css_custom_properties(&palette, None);

    // Spot-check one variable from each section
    assert!(css.contains("--bg:"), "base: --bg");
    assert!(css.contains("--error:"), "semantic: --error");
    assert!(css.contains("--syn-keyword:"), "syntax: --syn-keyword");
    assert!(css.contains("--ed-cursor:"), "editor: --ed-cursor");
    assert!(css.contains("--diff-added:"), "diff: --diff-added");
    assert!(css.contains("--ansi-red:"), "terminal: --ansi-red");
    assert!(css.contains("--ui-menu:"), "surface: --ui-menu");
    assert!(
        css.contains("--text-comment:"),
        "typography: --text-comment"
    );
}

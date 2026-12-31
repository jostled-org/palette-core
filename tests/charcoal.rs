use palette_core::contrast::validate_palette;
use palette_core::manifest::validate_fields;
use palette_core::{Color, ContrastLevel, Registry, ResolvedPalette, load_preset};

mod common;

const FAMILY: [&str; 3] = ["charcoal_ink", "charcoal", "charcoal_paper"];

#[test]
fn ink_uses_a_deeper_canvas_with_raised_charcoal_panels() {
    let ink = load_preset("charcoal_ink").unwrap().resolve();
    let charcoal = load_preset("charcoal").unwrap().resolve();
    assert_eq!(ink.base.background, charcoal.base.background_dark);
    assert_eq!(ink.surface.sidebar, Color::from_hex("#0E0E0E").unwrap());
    assert_eq!(ink.surface.float, charcoal.base.background);
    assert_eq!(
        ink.base.foreground_dark,
        Color::from_hex("#C6C6C6").unwrap()
    );
}

#[test]
fn charcoal_preserves_the_original_colors_and_button() {
    let p = load_preset("charcoal").unwrap().resolve();
    for (color, hex) in [
        (p.base.background, "#1B1B1B"),
        (p.base.background_dark, "#131313"),
        (p.base.background_highlight, "#2A2A2A"),
        (p.base.foreground, "#E2E2E2"),
        (p.base.foreground_dark, "#B4B4B4"),
        (p.base.border, "#353535"),
        (p.semantic.success, "#68DC95"),
        (p.semantic.warning, "#EFC284"),
        (p.semantic.error, "#FFB4AB"),
        (p.typography.title, "#FFFFFF"),
        (p.typography.selection_text, "#1A1C1C"),
    ] {
        assert_eq!(color, Color::from_hex(hex).unwrap());
    }
    let button = p.gradient("button").unwrap();
    assert_eq!(button.at(0.0), p.typography.title);
    assert_eq!(button.at(1.0), Color::from_hex("#D4D4D4").unwrap());
}

#[test]
fn charcoal_presets_export_all_colors_without_fallbacks() {
    let registry = Registry::new();
    for id in FAMILY {
        let p = registry.load(id).unwrap();
        let info = registry.list().find(|t| t.id.as_ref() == id).unwrap();
        let meta = p.meta.as_ref().unwrap();
        assert_eq!(meta.preset_id.as_ref(), id);
        assert_eq!(meta.name, info.name);
        assert_eq!(meta.style, info.style);
        assert_eq!(info.is_light, id == "charcoal_paper");
        let manifest = common::load_preset(id);
        assert!(validate_fields(&manifest).is_empty());
        // Resolving a complete preset adds no missing colors or inherited styles.
        assert_eq!(p.to_css(), p.resolve().to_css(), "{id}");
        assert!(p.syntax_style.keywords.unwrap().bold);
        assert!(p.syntax_style.comments.unwrap().italic);
    }
}

fn check_text(fg: Color, bg: Color) {
    assert!(fg.meets_level(&bg, ContrastLevel::AaNormal), "{fg} on {bg}");
}

fn check_indicator(fg: Color, bg: Color) {
    assert!(fg.contrast_ratio(&bg) >= 3.0, "{fg} on {bg}");
}

fn check_surfaces(p: &ResolvedPalette) {
    for bg in [
        p.base.background,
        p.base.background_dark,
        p.base.background_highlight,
        p.surface.menu,
        p.surface.sidebar,
        p.surface.statusline,
        p.surface.float,
        p.surface.popup,
        p.surface.overlay,
        p.surface.highlight,
        p.surface.focus,
    ] {
        check_text(p.base.foreground, bg);
        check_text(p.base.foreground_dark, bg);
        check_text(p.typography.title, bg);
        check_text(p.typography.link, bg);
        for (_, fg) in p.semantic.all_slots() {
            check_text(*fg, bg);
        }
        check_indicator(p.base.border_highlight, bg);
        check_indicator(p.surface.selection, bg);
        check_indicator(p.surface.search, bg);
    }
}

#[test]
fn charcoal_meets_aa_without_contrast_adjustment() {
    for id in FAMILY {
        let palette = load_preset(id).unwrap();
        let violations = validate_palette(&palette, ContrastLevel::AaNormal);
        assert!(violations.is_empty(), "{id} {violations:?}");
        let p = palette.resolve();
        check_surfaces(&p);
        check_text(p.typography.line_number, p.typography.gutter);
        check_text(p.typography.selection_text, p.surface.selection);
        check_text(p.editor.search_fg, p.surface.search);
        check_text(p.base.foreground, p.diff.text_bg);
        for (_, fg) in p.syntax.all_slots() {
            check_text(*fg, p.base.background_highlight);
            check_text(*fg, p.surface.float);
        }
        for bg in p.gradient("button").unwrap().sample(33) {
            check_text(p.typography.selection_text, bg);
            check_indicator(bg, p.base.background);
        }
    }
}

#[cfg(feature = "platform")]
#[test]
fn charcoal_platform_colors_meet_aa() {
    for id in FAMILY {
        let palette = load_preset(id).unwrap();
        let terminal = &palette.platform["terminal"];
        let web = &palette.platform["web"];
        assert_eq!(web.background, palette.base.background);
        check_text(web.foreground.unwrap(), web.background.unwrap());
        check_text(terminal.foreground.unwrap(), terminal.background.unwrap());
        for (_, fg) in palette.terminal.populated_slots() {
            check_text(*fg, terminal.background.unwrap());
        }
    }
}

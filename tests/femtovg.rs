#![cfg(feature = "femtovg")]

use femtovg::{Color as VgColor, Paint};
use palette_core::femtovg::{
    gradient_stops, linear_gradient, radial_gradient, solid_paint, to_color, to_color_with_alpha,
};
use palette_core::manifest::PaletteManifest;
use palette_core::{Color, ColorSpace, Gradient, GradientStop, Palette, ResolvedPalette};

const RGB: Color = Color {
    r: 17,
    g: 96,
    b: 231,
};

#[test]
fn opaque_color_and_solid_paint_preserve_channels() {
    let expected = VgColor::rgb(17, 96, 231);
    assert_eq!(to_color(&RGB), expected);
    assert_paint(solid_paint(&RGB), Paint::color(expected));
}

#[test]
fn alpha_does_not_premultiply_rgb() {
    for alpha in [0, 127, 255] {
        assert_eq!(
            to_color_with_alpha(&RGB, alpha),
            VgColor::rgba(17, 96, 231, alpha)
        );
    }
}

// Paint has no public getters or PartialEq. Compare against a native paint
// built by the same version of FemtoVG so no debug format is hard-coded.
fn assert_paint(actual: Paint, expected: Paint) {
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
}

fn resolved_palette() -> ResolvedPalette {
    let manifest = PaletteManifest::from_toml(
        r##"
        [base]
        background = "#000000"
        foreground = "#1160E7"

        [gradient.lab]
        stops = [
            { color = "base.background", at = 0.0 },
            { color = "base.foreground", at = 0.27 },
            { color = "#FF8800", at = 1.0 },
        ]

        [gradient.lch]
        space = "oklch"
        stops = ["base.background", "base.foreground"]
    "##,
    )
    .unwrap();
    Palette::from_manifest(&manifest).unwrap().resolve()
}

#[test]
fn both_paints_use_perceptual_samples_and_caller_geometry() {
    let palette = resolved_palette();
    for name in ["lab", "lch"] {
        let gradient = palette.gradient(name).unwrap();
        let stops = gradient_stops(gradient).collect::<Vec<_>>();
        assert_grid(gradient, &stops);
        assert_paint(
            linear_gradient(gradient, (2.0, 3.0), (101.0, 55.0)),
            Paint::linear_gradient_stops(2.0, 3.0, 101.0, 55.0, stops.iter().copied()),
        );
        assert_paint(
            radial_gradient(gradient, (11.0, 19.0), 4.0, 27.0),
            Paint::radial_gradient_stops(11.0, 19.0, 4.0, 27.0, stops),
        );
    }
}

fn assert_grid(gradient: &Gradient, stops: &[(f32, VgColor)]) {
    assert!(stops.windows(2).all(|pair| pair[0].0 < pair[1].0));
    for i in 0..=255 {
        let t = f64::from(i) / 255.0;
        assert!(
            stops.contains(&(t as f32, to_color(&gradient.at(t)))),
            "missing sample at {t}"
        );
    }
}

#[test]
fn uneven_token_stop_is_kept_between_grid_points() {
    let palette = resolved_palette();
    let stops = gradient_stops(palette.gradient("lab").unwrap()).collect::<Vec<_>>();
    assert_eq!(stops.len(), 257);
    assert!(stops.contains(&(0.27, to_color(&RGB))));
}

#[test]
fn coincident_stops_replace_grid_sample_in_order_and_inset_edges_are_padded() {
    let black = Color::default();
    let edge = 85.0 / 255.0;
    let gradient = Gradient::new(
        [
            GradientStop {
                position: 0.1,
                color: black,
            },
            GradientStop {
                position: edge,
                color: black,
            },
            GradientStop {
                position: edge,
                color: RGB,
            },
            GradientStop {
                position: 0.9,
                color: RGB,
            },
        ],
        ColorSpace::OkLab,
    )
    .unwrap();
    let stops = gradient_stops(&gradient).collect::<Vec<_>>();
    assert_eq!(stops.first(), Some(&(0.0, to_color(&black))));
    assert_eq!(stops.last(), Some(&(1.0, to_color(&RGB))));
    assert!(stops.contains(&(0.1, to_color(&black))));
    assert!(stops.contains(&(0.9, to_color(&RGB))));
    let at_edge = stops
        .iter()
        .filter(|(at, _)| *at == edge as f32)
        .map(|(_, c)| *c);
    assert!(at_edge.eq([to_color(&black), to_color(&RGB)]));
}

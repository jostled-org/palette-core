//! FemtoVG colors and paints for caller-supplied geometry.
//!
//! Both gradient paints use [`gradient_stops`] to preserve palette-core's
//! interpolation at sample points. FemtoVG approximates the colors between
//! samples in sRGB. Reuse the paint while its gradient and geometry stay fixed.

use ::femtovg::{Color as VgColor, Paint};

use crate::{Color, Gradient};

/// Convert an RGB color to opaque sRGB.
pub fn to_color(color: &Color) -> VgColor {
    to_color_with_alpha(color, u8::MAX)
}

/// Convert to straight RGBA with opacity from 0 (transparent) to 255 (opaque).
pub fn to_color_with_alpha(color: &Color, alpha: u8) -> VgColor {
    VgColor::rgba(color.r, color.g, color.b, alpha)
}

/// Create an opaque solid fill or stroke.
pub fn solid_paint(color: &Color) -> Paint {
    Paint::color(to_color(color))
}

/// Merge authored stops with 256 evenly spaced [`Gradient::at`] samples.
///
/// The positions `i / 255` match FemtoVG's gradient texture, including both
/// endpoints. At the same `f32` position, original stops replace the sample
/// in declaration order, preserving both sides of a hard transition.
pub fn gradient_stops(gradient: &Gradient) -> impl Iterator<Item = (f32, VgColor)> + '_ {
    let mut stops = gradient.stops().iter().peekable();
    let mut grid = (0..=u8::MAX).map(|i| f64::from(i) / 255.0).peekable();
    std::iter::from_fn(move || {
        match (stops.peek(), grid.peek()) {
            (Some(stop), Some(&t)) if stop.position as f32 == t as f32 => {
                grid.next();
            }
            (Some(stop), Some(&t)) if stop.position < t => {}
            (Some(_), None) => {}
            _ => return grid.next().map(|t| (t as f32, to_color(&gradient.at(t)))),
        }
        stops
            .next()
            .map(|stop| (stop.position as f32, to_color(&stop.color)))
    })
}

/// Create a linear paint from the start point to the end point.
pub fn linear_gradient(gradient: &Gradient, start: (f32, f32), end: (f32, f32)) -> Paint {
    Paint::linear_gradient_stops(start.0, start.1, end.0, end.1, gradient_stops(gradient))
}

/// Create a circular paint centered at `center`, from the inner to the outer radius.
pub fn radial_gradient(
    gradient: &Gradient,
    center: (f32, f32),
    inner_radius: f32,
    outer_radius: f32,
) -> Paint {
    Paint::radial_gradient_stops(
        center.0,
        center.1,
        inner_radius,
        outer_radius,
        gradient_stops(gradient),
    )
}

//! Run with `cargo run --example femtovg --features femtovg`.

use femtovg::{Canvas, Path, renderer::Void};
use palette_core::femtovg::{linear_gradient, radial_gradient, solid_paint};
use palette_core::manifest::PaletteManifest;
use palette_core::{Palette, PaletteError};

#[derive(Debug, thiserror::Error)]
enum ExampleError {
    #[error(transparent)]
    Palette(#[from] PaletteError),
    #[error("missing brand gradient")]
    MissingGradient,
    #[error("could not create canvas")]
    Canvas(#[from] femtovg::ErrorKind),
}

fn main() -> Result<(), ExampleError> {
    let manifest = PaletteManifest::from_toml(
        r##"
        [base]
        background = "#1A1B26"
        foreground = "#C0CAF5"

        [gradient.brand]
        space = "oklch"
        stops = ["#7AA2F7", "#BB9AF7", "base.foreground"]
        "##,
    )?;
    let palette = Palette::from_manifest(&manifest)?.resolve();
    let brand = palette
        .gradient("brand")
        .ok_or(ExampleError::MissingGradient)?;
    let background = solid_paint(&palette.base.background);
    let banner = linear_gradient(brand, (0.0, 0.0), (320.0, 0.0));
    let badge = radial_gradient(brand, (160.0, 80.0), 0.0, 32.0);

    // Void exercises drawing commands without opening a window or using a GPU.
    let mut canvas = Canvas::new(Void)?;
    canvas.set_size(320, 120, 1.0);
    let mut panel = Path::new();
    panel.rect(0.0, 0.0, 320.0, 120.0);
    canvas.fill_path(&panel, &background);
    let mut strip = Path::new();
    strip.rect(0.0, 0.0, 320.0, 32.0);
    canvas.fill_path(&strip, &banner);
    let mut circle = Path::new();
    circle.circle(160.0, 80.0, 32.0);
    canvas.fill_path(&circle, &badge);
    canvas.flush_to_output(());
    println!("Brand midpoint is {}", brand.at(0.5));
    Ok(())
}

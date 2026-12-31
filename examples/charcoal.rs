//! Generate a standalone comparison with scoped CSS and the optional terminal overrides.
//! Run `cargo run --example charcoal --features platform > charcoal.html`.

use palette_core::{PaletteError, load_preset};

fn specimen(id: &str, title: &str, styles: &mut String) -> Result<Box<str>, PaletteError> {
    let palette = load_preset(id)?;
    let base = palette.resolve().base;
    let mode = match base.background.is_light() {
        true => "light",
        false => "dark",
    };
    let css = palette.to_css_scoped(&format!("#{id}"), None);
    styles.push_str(&css);
    let terminal = palette.platform.get("terminal");
    let bg = terminal
        .and_then(|p| p.background)
        .unwrap_or(base.background);
    let fg = terminal
        .and_then(|p| p.foreground)
        .unwrap_or(base.foreground);
    Ok(format!(
        include_str!("charcoal/specimen.html"),
        id = id,
        title = title,
        mode = mode,
        bg = bg,
        fg = fg,
        ratio = fg.contrast_ratio(&bg),
        base_bg = base.background,
        base_ratio = base.foreground.contrast_ratio(&base.background),
        css = css,
    )
    .into_boxed_str())
}

fn main() -> Result<(), PaletteError> {
    let mut styles = String::from(include_str!("charcoal/style.css"));
    let ink = specimen("charcoal_ink", "Ink", &mut styles)?;
    let dark = specimen("charcoal", "Charcoal", &mut styles)?;
    let light = specimen("charcoal_paper", "Paper", &mut styles)?;
    println!(
        include_str!("charcoal/index.html"),
        styles = styles,
        ink = ink,
        dark = dark,
        light = light,
    );
    Ok(())
}

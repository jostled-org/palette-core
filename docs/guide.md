# Guide

Presets, rendering targets, theme switching, custom themes, and utilities. For a quick start, see the [README](../README.md). For CSS variable names, see the [CSS variables reference](css-variables.md).

## Loading presets

Built-in presets are compiled into the binary. `load_preset()` returns `Result<Palette, PaletteError>`.

```rust
use palette_core::load_preset;

let palette = load_preset("tokyonight").unwrap();
```

`load_preset()` resolves inheritance for variant presets (e.g. `tokyonight_storm` inherits from `tokyonight`). Returns `Err(UnknownPreset)` if the ID is not recognized.

For user-provided TOML files, use `load_preset_file()` or a `Registry` — those paths can genuinely fail (missing file, bad TOML, broken inheritance chain).

### Fallback when loading fails

`Palette` implements `Default` — a neutral dark palette with base, semantic, and surface colors. Use it as a safe fallback:

```rust
use palette_core::Palette;

let palette = reg.load(&user_choice).unwrap_or_default();
```

Or combine with `load_preset()` for a two-tier fallback:

```rust
use palette_core::{load_preset, Palette};

let palette = load_preset(&user_choice)
    .or_else(|_| load_preset("tokyonight"))
    .unwrap_or_default();
```

The default palette covers `base`, `semantic`, and `surface` slots. Syntax, editor, terminal, and diff slots are `None` — downstream renderers should apply their own defaults for those.

## Resolved palettes

`Palette` fields are `Option<Color>` — absent slots mean the theme defers to the renderer. Call `resolve()` to fill all gaps from `Palette::default()`, producing a `ResolvedPalette` where every slot is a concrete `Color`.

```rust
use palette_core::load_preset;

let palette = load_preset("tokyonight").unwrap();
let resolved = palette.resolve();
// resolved.base.background is Color, not Option<Color>
```

Use `resolve_with()` to fill gaps from a custom fallback instead of the built-in default.

```rust
let custom_fallback = palette_core::load_preset("nord").unwrap();
let resolved = palette.resolve_with(&custom_fallback);
```

## Theme classification

```rust
use palette_core::load_preset;

let palette = load_preset("github_light").unwrap();
let resolved = palette.resolve();
assert!(resolved.is_light());

let dark = load_preset("tokyonight").unwrap().resolve();
assert!(!dark.is_light());
```

`is_light()` checks background luminance against the WCAG midpoint (0.179).

For theme pickers, `ThemeInfo.is_light` gives the same answer without loading the full palette:

```rust
use palette_core::Registry;

let reg = Registry::new();
let (light, dark): (Vec<_>, Vec<_>) = reg.list().iter().partition(|t| t.is_light);
```

WASM:

```js
const palette = preset("github_light");
palette.isLight(); // true

const reg = new JsRegistry();
const darkThemes = reg.list().filter(t => !t.isLight());
```

## Style modifiers

Syntax tokens can carry bold, italic, and underline modifiers alongside their colors. These live in the `[syntax_style]` TOML section and the `Palette.syntax_style` field.

```toml
[syntax_style]
keywords = "italic"
comments = "italic"
comments_doc = "bold,italic"
```

```rust
use palette_core::load_preset;

let palette = load_preset("tokyonight").unwrap();
for (name, style) in palette.syntax_style.populated_slots() {
    println!("{name}: {style}");
}
```

Style modifiers follow the same parent→child fallback chain as syntax colors. Setting `keywords = "italic"` applies italic to `keywords_control`, `keywords_import`, and `keywords_operator` unless they have their own explicit style.

Resolved styles (`ResolvedSyntaxStyles`) fill absent slots with `StyleModifiers::default()` (no modifiers). CSS export appends `--syn-*-style` variables for non-empty modifiers.

## Rendering targets

### CSS

```rust
use palette_core::load_preset;

let palette = load_preset("tokyonight").unwrap();
let css = palette.to_css();
```

Use the partial export for overrides. To match a native renderer, export the same resolved palette. This includes all color slots, nonempty syntax styles and named gradients.

```rust
let scoped = palette.to_css_scoped("[data-theme=\"tokyonight\"]", None);
let prefixed = palette.to_css_scoped(":root", Some("app")); // --app-bg, --app-fg, ...
let resolved = palette.resolve_with_contrast(palette_core::ContrastLevel::AaNormal);
let complete = resolved.to_css();
let pane = resolved.to_css_scoped(".pane", Some("app"));
```

See the [CSS variables reference](css-variables.md) for the full variable list.

### Terminal (ratatui)

Requires the `terminal` feature.

```rust
use palette_core::load_preset;
use palette_core::terminal::to_terminal_theme;

let palette = load_preset("catppuccin").unwrap();
let theme = to_terminal_theme(&palette);
// theme.base.background, theme.syntax.keywords, etc.
```

For a resolved theme where every slot is a concrete `RatatuiColor`:

```rust
use palette_core::terminal::to_resolved_terminal_theme;

let resolved = palette.resolve();
let theme = to_resolved_terminal_theme(&resolved);
// theme.base.background is RatatuiColor, not Option<RatatuiColor>
```

#### Accent color cycling

`chromatic()` returns the 12 non-grayscale ANSI colors for cycling across panels or chart series:

```rust
let colors = theme.terminal.chromatic();
for (i, panel) in panels.iter().enumerate() {
    let accent = colors[i % colors.len()];
    // ...
}
```

#### Theme picker

Feed `Registry::list()` into a ratatui `List` for a theme selection UI:

```rust
use ratatui::widgets::{List, ListItem};
use palette_core::Registry;

let reg = Registry::new();
let items: Vec<ListItem> = reg
    .list()
    .map(|t| ListItem::new(format!("{} ({})", t.name, t.style)))
    .collect();
let list = List::new(items).highlight_symbol("▶ ");
```

Group by light/dark using `is_light`:

```rust
let (light, dark): (Vec<_>, Vec<_>) = reg.list().partition(|t| t.is_light);
```

When the user selects a theme, load it by ID:

```rust
let palette = reg.load(&selected_id)?;
let theme = to_terminal_theme(&palette);
```

### egui

Requires the `egui` feature.

```rust
use palette_core::load_preset;
use palette_core::egui::to_egui_visuals;

let palette = load_preset("github_dark").unwrap();
ctx.set_visuals(to_egui_visuals(&palette));
```

### FemtoVG

Enable `femtovg` to create colors and paints without a window or GPU context.
Use `to_color` for opaque RGB or `to_color_with_alpha` for straight RGBA.
Alpha ranges from 0 (transparent) to 255 (opaque).

```rust
use palette_core::femtovg::{linear_gradient, radial_gradient, solid_paint};

let resolved = palette.resolve();
let background = solid_paint(&resolved.base.background);
if let Some(brand) = resolved.gradient("brand") {
    let banner = linear_gradient(brand, (0.0, 0.0), (320.0, 0.0));
    let badge = radial_gradient(brand, (160.0, 80.0), 0.0, 32.0);
}
```

Both paints use `gradient_stops` to sample `Gradient::at` at 256 positions
from 0 to 1, spaced 1/255 apart. This matches FemtoVG 0.29.1's gradient
texture. Original stops keep their colors and order, including unevenly
spaced stops and hard transitions. Positions convert to `f32`. Where a stop
and a sample coincide, the stop takes precedence.

FemtoVG interpolates in sRGB between samples, so rendered colors approximate
the OKLab or OKLCH curve. Very narrow transitions can blur at texture
resolution. Reuse each paint until its gradient or geometry changes.

Run the [headless example](../examples/femtovg.rs) with
`cargo run --example femtovg --features femtovg`. It resolves a theme and
submits all three fills to FemtoVG's `Void` renderer.

### syntect

Requires the `syntect` feature.

```rust
use palette_core::load_preset;
use palette_core::syntect::to_syntect_theme;

let palette = load_preset("tokyonight").unwrap();
let resolved = palette.resolve();
let theme = to_syntect_theme(&resolved, &resolved.syntax_style);
```

The returned `Theme` populates global settings (foreground, background, caret, selection, gutter) from the resolved palette's base and editor colors. Each of the 38 syntax fields maps to one or more TextMate scope selectors, with font styles (bold, italic, underline) carried through.

Pass the theme directly to syntect's highlighter:

```rust,ignore
use syntect::easy::HighlightLines;

let mut h = HighlightLines::new(syntax, &theme);
```

### JSON

Requires the `snapshot` feature.

```rust
use palette_core::load_preset;

let palette = load_preset("nord").unwrap();
let json = palette.to_json()?;
```

### WASM

Requires the `wasm` feature.

```js
import { preset, loadPresetCss } from "palette-core";

const palette = preset("tokyonight");   // returns palette or undefined
console.log(palette.name());            // "TokyoNight (Night)"
console.log(palette.toCss());           // :root { --bg: ...; --fg: ...; }
const complete = palette.resolve().toCss();
const pane = palette.resolveWithContrast("aa").toCssScoped(".pane", "app");

const css = loadPresetCss("dracula");   // :root { ... }
```

`resolveWithContrast` accepts `"aa"`, `"aa-large"`, `"aaa"` and `"aaa-large"`. An unknown level throws an error.

## Theme switching with Registry

`Registry` holds all loaded presets in one namespace. Load a default at startup. Let users pick from the list.

```rust
use palette_core::Registry;

let reg = Registry::new();

// Populate a settings menu
for info in reg.list() {
    println!("{} ({})", info.name, info.style);
}

// Load the user's choice
let palette = reg.load("catppuccin")?;
```

### CSS — generate all themes for live switching

```rust
use palette_core::Registry;

let reg = Registry::new();
let mut css = String::new();
for info in reg.list() {
    let palette = reg.load(&info.id)?;
    let selector = format!("[data-theme=\"{}\"]", info.id);
    css.push_str(&palette.to_css_scoped(&selector, None));
}
```

Switch themes in the browser by setting a data attribute:

```js
document.documentElement.dataset.theme = "catppuccin";
```

Reference the variables in CSS:

```css
body {
    background: var(--bg);
    color: var(--fg);
}
```

### Terminal — swap themes at runtime

```rust
use palette_core::Registry;
use palette_core::terminal::to_terminal_theme;

let reg = Registry::new();
let theme = to_terminal_theme(&reg.load("tokyonight_storm")?);
```

### WASM

```js
import { JsRegistry } from "palette-core";

const reg = new JsRegistry();
const themes = reg.list(); // [{id, name, style}, ...]

const palette = reg.load("dracula");
```

## Developer-defined custom presets

Add your own presets — full themes or variants that inherit from a built-in.

**Variant that inherits from a built-in:**

```toml
# corporate_dark.toml
[meta]
name = "Corporate Dark"
preset_id = "corporate_dark"
schema_version = "1"
style = "dark"
kind = "preset-variant"
inherits = "tokyonight"

[semantic]
error = "#FF3333"
info = "#0099FF"
```

This theme gets all of tokyonight's colors, overriding only the semantic values.

**Full custom preset:**

```toml
# brand.toml
[meta]
name = "Brand Theme"
preset_id = "brand"
schema_version = "1"
style = "light"
kind = "preset-base"

[base]
background = "#FFFFFF"
foreground = "#1A1A1A"

[semantic]
error = "#CC0000"
success = "#008800"
```

**Register and use:**

```rust
use std::path::Path;
use palette_core::Registry;

let mut reg = Registry::new();

// Add a single file
reg.add_file(Path::new("themes/corporate_dark.toml"))?;

// Or add an entire directory of .toml files
reg.add_dir(Path::new("themes/"))?;

// Custom themes appear alongside built-ins
for info in reg.list() {
    println!("{}: {} ({})", info.id, info.name, info.style);
}

// Inheritance resolves automatically
let palette = reg.load("corporate_dark")?;
```

Custom variants can inherit from built-ins or from other custom presets already in the registry.

**WASM**

```js
import { JsRegistry } from "palette-core";

const reg = new JsRegistry();
reg.addToml(corporateDarkToml);

const palette = reg.load("corporate_dark");
```

## End-user-defined presets

Let your users load their own theme files at runtime. The same registry handles built-in, developer, and user themes.

```rust
use std::path::Path;
use palette_core::Registry;

let mut reg = Registry::new();

// Developer themes ship with the app
reg.add_dir(Path::new("themes/"))?;

// End-user themes loaded from a config directory
let user_themes_dir = dirs::config_dir()
    .map(|d| d.join("myapp/themes"));

if let Some(dir) = user_themes_dir.as_deref() {
    if dir.is_dir() {
        reg.add_dir(dir)?;
    }
}

// All themes — built-in, developer, and user — are in one list
for info in reg.list() {
    println!("{}: {} ({})", info.id, info.name, info.style);
}

let palette = reg.load(&user_selected_theme_id)?;
```

A user preset with the same `preset_id` as an existing theme replaces it, so users can override built-ins or developer themes.

User presets support inheritance — a user can write a variant that inherits from any theme already in the registry:

```toml
# ~/.config/myapp/themes/my_nord.toml
[meta]
name = "My Nord"
preset_id = "my_nord"
schema_version = "1"
style = "dark"
kind = "preset-variant"
inherits = "nord"

[base]
background = "#1a1a2e"
```

**WASM — user-supplied TOML string**

```js
const reg = new JsRegistry();
reg.addToml(userTomlString);
const palette = reg.load("my_nord");
```

## Contrast validation

Check foreground/background pairs against WCAG 2.1 contrast thresholds.

```rust
use palette_core::{load_preset, ContrastLevel};
use palette_core::contrast::validate_palette;

let palette = load_preset("tokyonight").unwrap();
let violations = validate_palette(&palette, ContrastLevel::AaNormal);
for v in &violations {
    println!("{} on {}: {:.2}:1", v.foreground_label, v.background_label, v.ratio);
}
```

Available levels: `AaNormal`, `AaLarge`, `AaaNormal`, `AaaLarge`.

### Auto-fix with `resolve_with_contrast`

`resolve_with_contrast` resolves a palette and nudges failing foreground colors until they meet the requested contrast level. Only HSL lightness is adjusted — hue and saturation are preserved. Background colors are never modified.

```rust
use palette_core::{load_preset, ContrastLevel};

let palette = load_preset("catppuccin").unwrap();
let resolved = palette.resolve_with_contrast(ContrastLevel::AaNormal);
// All foreground/background pairs now meet AA normal (≥ 4.5:1)
```

For individual color pairs, use `nudge_foreground` directly:

```rust
use palette_core::Color;
use palette_core::contrast::{nudge_foreground, ContrastLevel};

let fg = Color::from_hex("#777777").unwrap();
let bg = Color::from_hex("#808080").unwrap();
let fixed = nudge_foreground(fg, bg, ContrastLevel::AaNormal);
```

## Color manipulation

```rust
use palette_core::Color;

let base = Color::from_hex("#1a1b26")?;

let hover = base.lighten(0.1);
let disabled = base.desaturate(0.3);
let accent = base.rotate_hue(180.0);
let overlay = base.blend(Color::from_hex("#FF0000")?, 0.5);
let ratio = base.contrast_ratio(&Color::from_hex("#FFFFFF")?);
```

Methods: `lighten`, `darken`, `saturate`, `desaturate`, `rotate_hue`, `blend`, `contrast_ratio`, `meets_level`. Amounts are absolute (CSS color model). Non-finite inputs return the color unchanged.

## Gradients

Define multi-stop color gradients in your theme TOML. Stops can be hex colors or token references to palette fields. Interpolation runs in OKLab (perceptually uniform) by default, with OKLCH for hue-focused ramps.

### TOML syntax

```toml
[gradient.heat]
stops = ["#2563EB", "#F59E0B", "#EF4444"]

[gradient.brand]
stops = ["base.background", "semantic.info"]
```

### Explicit positions

By default, stops are evenly spaced across \[0, 1\]. Use table syntax for custom positions:

```toml
[gradient.custom]
stops = [
  { color = "base.background", at = 0.0 },
  { color = "semantic.info", at = 0.7 },
  { color = "semantic.error", at = 1.0 },
]
```

### Interpolation color space

The default is OKLab — perceptually uniform, no muddy midtones on complementary pairs. For rainbow ramps where chroma should stay high through the middle, use OKLCH:

```toml
[gradient.rainbow]
stops = ["#FF0000", "#00FF00", "#0000FF"]
space = "oklch"
```

### Using gradients in Rust

```rust
use palette_core::load_preset;

let palette = load_preset("charcoal_ink").unwrap();
let resolved = palette.resolve();

if let Some(gradient) = resolved.gradient("button") {
    let mid = gradient.at(0.5);          // interpolate at position
    let ramp = gradient.sample(8);       // 8 evenly spaced colors
    let css = gradient.to_css();         // linear-gradient(in oklab, ...)
}
```

### CSS export

`to_css()` produces a valid CSS `linear-gradient()` expression. Evenly spaced stops omit explicit positions (CSS default behavior).

```rust
use palette_core::gradient::{Gradient, GradientStop, ColorSpace};
use palette_core::Color;

let stops = vec![
    GradientStop { color: Color::from_hex("#2563EB").unwrap(), position: 0.0 },
    GradientStop { color: Color::from_hex("#F59E0B").unwrap(), position: 0.5 },
    GradientStop { color: Color::from_hex("#EF4444").unwrap(), position: 1.0 },
];
let gradient = Gradient::new(stops, ColorSpace::OkLch).unwrap();
assert!(gradient.to_css().starts_with("linear-gradient(in oklch,"));
```

### WASM

```js
const palette = preset("charcoal_ink");
const gradient = palette.gradient("button");
if (gradient) {
    gradient.at(0.5);      // "#RRGGBB"
    gradient.sample(8);    // ["#...", "#...", ...]
    gradient.toCss();      // "linear-gradient(in oklab, ...)"
}
```

## Platform overrides

Per-platform color overrides for themes that need different values on different targets. Requires the `platform` feature.

```rust
let manifest = palette_core::manifest::PaletteManifest::from_toml(toml_str)?;
let overrides = palette_core::platform::from_sections(&manifest.platform)?;
// overrides["terminal"].background, overrides["web"].foreground, etc.
```

## Preset format

Base presets define all sections. Variants declare `inherits` in `[meta]` and override only differing values.

```toml
[meta]
name = "My Theme Storm"
preset_id = "my_theme_storm"
schema_version = "1"
style = "storm"
kind = "preset-variant"
inherits = "my_theme"

[base]
background = "#24283b"
```

Sections: `base`, `semantic`, `diff`, `surface`, `typography`, `syntax`, `editor`, `terminal`, `syntax_style`.

## Feature flags

| Feature | Dependency | What it adds |
|---------|------------|--------------|
| `terminal` | `ratatui` | `Palette` → `ratatui::style::Color` maps |
| `egui` | `egui` | `Palette` → `egui::Visuals` |
| `femtovg` | `femtovg` | RGB and RGBA colors, solid paints, linear and radial gradients |
| `snapshot` | `serde_json` | JSON serialization of `Palette` |
| `syntect` | `syntect` | `Palette` → `syntect::highlighting::Theme` |
| `platform` | — | Parse `[platform.terminal]` / `[platform.web]` overrides |
| `wasm` | `wasm-bindgen`, `js-sys` | JavaScript bindings (includes `snapshot`) |
| `full` | all except `wasm` | `terminal` + `egui` + `femtovg` + `snapshot` + `syntect` + `platform` |

Core functionality — parsing, merge, CSS export, WCAG contrast, color manipulation — requires no optional dependencies.

## Bundled presets

| Family | Presets |
|--------|--------|
| Ayu | `ayu_dark`, `ayu_light`, `ayu_mirage` |
| Catppuccin | `catppuccin`, `catppuccin_frappe`, `catppuccin_latte`, `catppuccin_macchiato` |
| [Charcoal](#charcoal-family) | `charcoal_ink`, `charcoal`, `charcoal_paper` |
| Dracula | `dracula` |
| Golden Hour | `golden_hour`, `golden_hour_dusk`, `golden_hour_twilight` |
| Everforest | `everforest_dark`, `everforest_light` |
| GitHub | `github_dark`, `github_light` |
| Gruvbox | `gruvbox_dark`, `gruvbox_light` |
| Kanagawa | `kanagawa` |
| Monokai | `monokai` |
| Nord | `nord` |
| One | `one_dark`, `one_light` |
| Rosé Pine | `rose_pine`, `rose_pine_dawn`, `rose_pine_moon` |
| Solarized | `solarized_dark`, `solarized_light` |
| TokyoNight | `tokyonight`, `tokyonight_storm`, `tokyonight_day`, `tokyonight_moon` |

All presets are embedded at compile time via `include_str!`. Use `preset_ids()` to list them programmatically.

### Charcoal family

| Preset | Canvas | Body text | Contrast | Terminal background |
|--------|--------|-----------|----------|---------------------|
| `charcoal_ink` | `#131313` | `#E2E2E2` | 14.34:1 | `#0E0E0E` |
| `charcoal` | `#1B1B1B` | `#E2E2E2` | 13.30:1 | `#131313` |
| `charcoal_paper` | `#FAFAFA` | `#1A1A1A` | 16.67:1 | `#F5F5F5` |

Ink uses the deepest canvas. Its sidebar recedes to near-black and its floating panels rise to Charcoal's canvas tone. Ink inherits from Charcoal. Paper is a light base with dark controls. All three use weight, italics, and shades of gray for syntax. Color highlights status, diagnostics, diffs, and terminal output.

Run the [comparison example](../examples/charcoal.rs) from the repository root and open `charcoal.html` in a browser. Toggle **Terminal** to see the optional platform background and the updated contrast ratio. Expand **CSS variables** to inspect each preset's scoped export.

```sh
cargo run --example charcoal --features platform > charcoal.html
```

The [family tests](../tests/charcoal.rs) check [WCAG 2.2 AA text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) of at least 4.5:1 for the tested pairs, including all 16 ANSI foregrounds on the terminal background and 33 samples along each button gradient. They also check [non-text contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html) of at least 3:1 for control outlines against the main surfaces.

- Pair `--gradient-button` and `--ui-sel` with `--text-sel`. Use `--ed-search-fg` on `--ui-search`.
- Reserve `--border` for decorative dividers. Use `--border-hi` for required control edges and an offset focus outline. The `--ui-focus` fill alone is too subtle to mark keyboard focus.
- Underline links and include labels or symbols for statuses and diffs. [Color alone](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html) can hide meaning.

Check contrast again after changing pairings, opacity, or backgrounds. WCAG conformance depends on the rendered interface, including keyboard operation and visible focus.

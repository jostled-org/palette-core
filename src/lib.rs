//! TOML-defined theme system with inheritance and multi-target export.
//!
//! palette-core parses theme files written in TOML, resolves single-level
//! inheritance between variants, and produces a [`Palette`] — a typed color
//! map covering base, semantic, syntax, editor, diff, surface, typography,
//! and terminal-ANSI slots.
//!
//! # Quick start
//!
//! ```
//! use palette_core::{load_preset, Registry};
//!
//! // Load a built-in theme (returns PaletteError on unknown ID)
//! let palette = load_preset("catppuccin").unwrap();
//!
//! // Same API, different preset
//! let palette = load_preset("tokyonight").unwrap();
//!
//! // Registry: built-ins + custom themes from disk
//! let mut reg = Registry::new();
//! if let Err(e) = reg.add_dir("./my-themes".as_ref()) {
//!     eprintln!("failed to load custom themes: {e}");
//! }
//! for info in reg.list() {
//!     println!("{}: {}", info.id, info.name);
//! }
//! ```
//!
//! # Export targets
//!
//! | Target | Feature | Function |
//! |--------|---------|----------|
//! | CSS custom properties | — | [`Palette::to_css`], [`ResolvedPalette::to_css`] |
//! | JSON snapshot | `snapshot` | `Palette::to_json` |
//! | ratatui `Color` | `terminal` | `terminal::to_terminal_theme` |
//! | egui `Visuals` | `egui` | `egui::to_egui_visuals` |
//! | FemtoVG paints | `femtovg` | `femtovg::solid_paint`, `femtovg::linear_gradient`, `femtovg::radial_gradient` |
//! | syntect `Theme` | `syntect` | `syntect::to_syntect_theme` |
//! | WASM/JS bindings | `wasm` | `wasm` module |

/// 8-bit RGB color type and hex parsing.
pub mod color;
/// Error types for theme loading and parsing.
pub mod error;
/// Raw TOML manifest types before color resolution.
pub mod manifest;
/// Single-level manifest inheritance (variant over base).
pub mod merge;
/// Resolved color palette and color-group structs.
pub mod palette;
/// Built-in preset registry and theme discovery.
pub mod registry;

/// WCAG 2.1 contrast ratio checking and palette validation.
pub mod contrast;
/// CSS custom-property export.
pub mod css;
/// Multi-stop color gradient with perceptual interpolation.
pub mod gradient;
/// HSL color manipulation: lighten, darken, saturate, blend.
pub mod manipulation;

pub use color::Color;
pub use contrast::ContrastLevel;
pub use error::PaletteError;
pub use gradient::{ColorSpace, Gradient, GradientColor, GradientDef, GradientStop};
pub use palette::{GradientDefs, Palette, PaletteMeta};
pub use registry::{Registry, ThemeInfo, load_preset, load_preset_file, preset_ids};

/// Text style modifiers for syntax tokens.
pub mod style;

/// Resolved palette types with concrete Color fields.
pub mod resolved;
pub use resolved::ResolvedPalette;
pub use style::StyleModifiers;

#[cfg(feature = "terminal")]
pub mod terminal;

#[cfg(feature = "platform")]
pub mod platform;

#[cfg(feature = "snapshot")]
pub mod snapshot;

#[cfg(feature = "egui")]
pub mod egui;

#[cfg(feature = "femtovg")]
pub mod femtovg;

/// syntect `Theme` generation from resolved palettes.
#[cfg(feature = "syntect")]
pub mod syntect;

#[cfg(feature = "wasm")]
pub mod wasm;

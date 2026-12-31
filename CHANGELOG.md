# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.16.5](https://github.com/jostled-org/palette-core/compare/v0.16.4...v0.16.5) - 2026-12-31

### Added

- *(presets)* add the Charcoal, Ink, and Paper theme family

## [0.16.4](https://github.com/jostled-org/palette-core/compare/v0.16.3...v0.16.4) - 2026-12-29

### Other

- *(changelog)* backfill release notes and migration guidance

## [0.16.3](https://github.com/jostled-org/palette-core/compare/v0.16.2...v0.16.3) - 2026-12-28

### Other

- name Jostled, LLC as copyright holder

## [0.16.2](https://github.com/jostled-org/palette-core/compare/v0.16.1...v0.16.2) - 2026-12-28

### Added

- Export complete themes with `ResolvedPalette::to_css()` and `to_css_scoped()`, including fallback colors, inherited syntax styles, and contrast adjustments.
- Export named gradients as CSS custom properties such as `--gradient-sky`. Partial palettes still omit unset colors, even when a gradient references them.
- Resolve palettes in WASM with `resolve()` or `resolveWithContrast(level)`, then export with `toCss()` or `toCssScoped()`.
- Convert between `Color` and RGB byte arrays (`[u8; 3]`) in either direction with `From` and `Into`.

## [0.16.1](https://github.com/jostled-org/palette-core/compare/v0.16.0...v0.16.1) - 2026-12-16

### Added

- The optional `femtovg` feature, included in `full`, converts colors with optional alpha and creates solid, linear, and radial paints.
- FemtoVG gradient paints combine the original stops with 256 perceptual samples to preserve hard transitions.

### Changed

- The `syntect` feature no longer enables Syntect's unused `default-themes` loader.

## [0.16.0](https://github.com/jostled-org/palette-core/compare/v0.15.0...v0.16.0) - 2026-12-05

### Changed

- [**breaking**] `to_color32()` and `to_egui_visuals()` now return egui 0.38 types. The `background_dark` color maps to `visuals.code.bg_color`.

### Other

- apply rustfmt 1.100 formatting
- allow unwrap in tests and fix test lint findings

## [0.15.0](https://github.com/jostled-org/palette-core/compare/v0.14.0...v0.15.0) - 2026-10-23

### Changed

- [**breaking**] The minimum supported Rust version is 1.95. Applications using `to_color32()` or `to_egui_visuals()` must use egui 0.37.

### Other

- ignore docs by default and publish public guides by negation

## [0.14.0](https://github.com/jostled-org/palette-core/compare/v0.13.0...v0.14.0) - 2026-04-08

### Added

- Define named gradients in TOML with hex colors or palette references. Themes can inherit or override gradients by name. Choose OKLab (default) or OKLCH interpolation.
- Look up a gradient with `ResolvedPalette::gradient()`, evaluate it with `at()` or `sample()`, and export it as a CSS `linear-gradient()` with `Gradient::to_css()`. WASM exposes lookup, sampling, and CSS export too.

### Changed

- [**breaking**] Struct literals now require `Palette::gradients` and `PaletteManifest::gradient`. Use `Palette::resolve()` to construct a `ResolvedPalette` because its gradient storage is private.
- [**breaking**] `Palette` and `ResolvedPalette` retain `PartialEq` but no longer implement `Eq`.
- [**breaking**] `PaletteError` gained six variants for insufficient, unsorted, out-of-range, or mixed-format stops, invalid token references, and unsupported color spaces.

## [0.13.0](https://github.com/jostled-org/palette-core/compare/v0.12.3...v0.13.0) - 2026-04-08

### Added

- Convert resolved palettes and syntax styles to Syntect themes with `to_syntect_theme()`. The optional `syntect` feature is included in `full`.
- Classify individual colors as light or dark with `Color::is_light()`.

### Changed

- [**breaking**] Raised the minimum supported Rust version from 1.85 to 1.92 and updated the egui integration from 0.33 to 0.34.

### Fixed

- `Registry::add_toml()` now uses the inherited background when classifying a custom theme that omits its own background.

## [0.12.3](https://github.com/jostled-org/palette-core/compare/v0.12.2...v0.12.3) - 2026-04-07

### Added

- A ratatui theme picker example in the guide.

### Fixed

- Updated WASM tests for the 31 bundled presets and limited the JavaScript error test to `wasm32` to prevent a panic on native targets.

### Other

- Updated dependencies and excluded local `.mcp.json` settings from Git.

## [0.12.2](https://github.com/jostled-org/palette-core/compare/v0.12.1...v0.12.2) - 2026-03-24

### Other

- Shared the code that generates terminal color groups and simplified the theme classification examples.

## [0.12.1](https://github.com/jostled-org/palette-core/compare/v0.12.0...v0.12.1) - 2026-03-24

### Other

- *(wasm)* remove unnecessary doc comments

## [0.12.0](https://github.com/jostled-org/palette-core/compare/v0.11.0...v0.12.0) - 2026-03-22

### Added

- Classify themes by background luminance with `ResolvedPalette::is_light()` or `isLight()` on WASM palettes and theme metadata.

### Changed

- [**breaking**] `ThemeInfo` gained an `is_light: bool` field so callers can filter the registry without loading each palette.
- Registration now reports invalid background hex values in custom themes.

## [0.11.0](https://github.com/jostled-org/palette-core/compare/v0.10.0...v0.11.0) - 2026-03-21

### Fixed

- Restored `terminal::style(fg, bg)`, removed in 0.9.0.

### Changed

- [**breaking**] `platform::from_sections()` returns the new `PaletteError::UnknownField` for keys other than `background` and `foreground`.
- Reuse background luminance across contrast checks and write style properties directly into the CSS output buffer.

## [0.10.0](https://github.com/jostled-org/palette-core/compare/v0.9.0...v0.10.0) - 2026-03-21

### Changed

- [**breaking**] `Palette` and `ResolvedPalette` now store `meta` as `Option<Arc<PaletteMeta>>`. `PaletteManifest` uses `Option<Arc<ManifestMeta>>` so clones share metadata.
- Reuse HSL values during contrast adjustment and build scoped CSS in a single buffer.

### Removed

- [**breaking**] Replaced `snapshot::to_json(&palette)` and `snapshot::to_json_value(&palette)` with `palette.to_json()` and `palette.to_json_value()`.

## [0.9.0](https://github.com/jostled-org/palette-core/compare/v0.8.6...v0.9.0) - 2026-03-21

### Changed

- [**breaking**] Renamed the `terminal_ansi` field to `terminal` on palettes and terminal themes. The palette color group is now `AnsiColors`, and the ratatui group is `TerminalAnsiColors`.
- [**breaking**] `Registry::add_toml()` now borrows `&str`. `Color::to_hex()` returns `Box<str>`, and `validate_palette()` and `validate_fields()` return boxed slices.
- egui hyperlinks now use `typography.link` without falling back to `semantic.info`.

### Removed

- [**breaking**] Use `load_preset(id)` in place of Rust's `preset(id)` and handle a `Result` instead of an `Option`. The JavaScript `preset()` binding remains available.
- [**breaking**] Removed `terminal::style()` and made `wasm::parse_contrast_level()` internal.

### Other

- Cleaned up terminal tests after removing the style helper.

## [0.8.6](https://github.com/jostled-org/palette-core/compare/v0.8.5...v0.8.6) - 2026-03-13

### Other

- Linked the README directly to the live CSS theme preview.

## [0.8.5](https://github.com/jostled-org/palette-core/compare/v0.8.4...v0.8.5) - 2026-03-13

### Other

- link to p3-demo repository in README

## [0.8.4](https://github.com/jostled-org/palette-core/compare/v0.8.3...v0.8.4) - 2026-03-13

### Other

- add resolve_with_contrast and nudge_foreground usage examples

## [0.8.3](https://github.com/jostled-org/palette-core/compare/v0.8.2...v0.8.3) - 2026-03-13

### Added

- Adjust foreground lightness to meet a WCAG contrast target with `Palette::resolve_with_contrast()`, `adjust_contrast()` on a resolved palette, or `nudge_foreground()` for a single pair.

### Fixed

- Corrected `diff.modified_bg` in `github_dark` and supplied the missing background in `github_light`.

## [0.8.2](https://github.com/jostled-org/palette-core/compare/v0.8.1...v0.8.2) - 2026-03-12

### Other

- skip expensive jobs on doc-only changes

## [0.8.1](https://github.com/jostled-org/palette-core/compare/v0.8.0...v0.8.1) - 2026-03-12

### Other

- add style modifiers and sub-token CSS variable documentation

## [0.8.0](https://github.com/jostled-org/palette-core/compare/v0.7.3...v0.8.0) - 2026-03-12

### Added

- Set bold, italic, and underline in `[syntax_style]`. Subtokens inherit their parent token's colors and styles. CSS, ratatui, and WASM expose the modifiers.
- Added subtoken colors and styles to all 31 presets and exposed `validate_fields()` to report unknown manifest keys.

### Changed

- [**breaking**] Palette, manifest, and terminal theme structs gained a `syntax_style` field. Handle `PaletteError::InvalidStyle` when matching errors exhaustively.
- The registry retains parsed manifests to avoid parsing the same TOML twice.

### Other

- simplify license wording in README

## [0.7.3](https://github.com/jostled-org/palette-core/compare/v0.7.2...v0.7.3) - 2026-03-11

### Other

- add downloads and deps.rs badges to README

## [0.7.2](https://github.com/jostled-org/palette-core/compare/v0.7.1...v0.7.2) - 2026-03-11

### Added

- Added `surface.focus` to all 31 presets and included foreground text on the focus background in contrast validation.

## [0.7.1](https://github.com/jostled-org/palette-core/compare/v0.7.0...v0.7.1) - 2026-03-08

### Added

- Cycle through the 12 chromatic ANSI colors with `chromatic()` on the resolved terminal color group. Build a ratatui style with `terminal::style(fg, bg)`.

## [0.7.0](https://github.com/jostled-org/palette-core/compare/v0.6.10...v0.7.0) - 2026-03-08

### Added

- Fill missing colors from the default palette with `Palette::resolve()` or a custom fallback with `resolve_with()`. The resulting `ResolvedPalette` has a concrete color in every slot.
- Convert a resolved palette to a `ResolvedTerminalTheme` with `to_resolved_terminal_theme()`.
- Added diff accents for added, modified, and removed lines across all presets. Look up CSS variable names with the public `css::css_name()` helper.

### Changed

- [**breaking**] `ManifestSection` now uses `HashMap<Arc<str>, Arc<str>>`. Callers that relied on `BTreeMap` ordering must sort keys explicitly.
- [**breaking**] The registry indexes themes by ID and caches loaded palettes. The cache uses `RefCell`, so `Registry` no longer implements `Sync`.

### Other

- Documented palette resolution and corrected the CSS export example and variable count.

## [0.6.10](https://github.com/jostled-org/palette-core/compare/v0.6.9...v0.6.10) - 2026-03-07

### Other

- resorted badges in README

## [0.6.9](https://github.com/jostled-org/palette-core/compare/v0.6.8...v0.6.9) - 2026-03-06

### Other

- *(readme)* add CI badge, update preset count, highlight Golden Hour

## [0.6.8](https://github.com/jostled-org/palette-core/compare/v0.6.7...v0.6.8) - 2026-03-06

### Other

- add CI workflow, cargo-deny, migrate paste to pastey, add missing rustdoc

## [0.6.7](https://github.com/jostled-org/palette-core/compare/v0.6.6...v0.6.7) - 2026-03-04

### Added

- Added three presets, bringing the total to 31. Use `golden_hour` for a light theme, `golden_hour_dusk` for dark, and `golden_hour_twilight` for near-black.

### Other

- Moved the feature, preset, color manipulation, and platform references from the README to the guide.

## [0.6.6](https://github.com/jostled-org/palette-core/compare/v0.6.5...v0.6.6) - 2026-03-01

### Other

- apply rustfmt to src and tests

## [0.6.5](https://github.com/jostled-org/palette-core/compare/v0.6.4...v0.6.5) - 2026-03-01

### Other

- add rustdoc comments across all public API surface

## [0.6.4](https://github.com/jostled-org/palette-core/compare/v0.6.3...v0.6.4) - 2026-03-01

### Fixed

- *(docs)* exclude wasm feature from docs.rs builds

### Other

- *(ci)* restore original release-plz workflow

## [0.6.3](https://github.com/jostled-org/palette-core/compare/v0.6.2...v0.6.3) - 2026-03-01

### Fixed

- *(ci)* quote expression in release job condition

### Other

- split release workflow into separate files
- run release job only when release PR merges

## [0.6.2](https://github.com/jostled-org/palette-core/compare/v0.6.1...v0.6.2) - 2026-02-28

### Other

- update repository URL to jostled-org

## [0.6.1](https://github.com/jostled-org/palette-core/compare/v0.6.0...v0.6.1) - 2026-02-27

### Other

- update repository URL to jem-os org

## [0.6.0](https://github.com/jostled-org/palette-core/compare/v0.5.1...v0.6.0) - 2026-02-25

### Added

- Use `Palette::default()` for a neutral dark fallback with base, semantic, and surface colors.

### Changed

- [**breaking**] `Palette::to_css()` now takes no arguments and emits a complete `:root` block. Use `to_css_scoped(selector, prefix)` for a custom selector or prefix and `css::to_css_custom_properties()` for bare declarations.
- [**breaking**] WASM's `toCss()` and `loadPresetCss(id)` also emit `:root` blocks and no longer accept a prefix. Use `toCssScoped(selector, prefix)` for prefixed output.

## [0.5.1](https://github.com/jostled-org/palette-core/compare/v0.5.0..v0.5.1) - 2026-02-25

### Added

- Look up a built-in theme with `preset(id)`. Unknown IDs return `None` in Rust and `undefined` in JavaScript.

## [0.5.0](https://github.com/jostled-org/palette-core/compare/v0.4.0...v0.5.0) - 2026-02-24

### Changed

- [**breaking**] CSS export uses shorter names such as `--bg` and `--syn-keyword`. Pass `None` to omit the prefix or `Some("app")` to produce names such as `--app-bg`.
- [**breaking**] `Registry::list()` and `Registry::by_style()` now return iterators over `&ThemeInfo`. Use `.collect::<Vec<_>>()` when you need a vector.

## [0.4.0](https://github.com/jostled-org/palette-core/compare/v0.3.6...v0.4.0) - 2026-02-24

### Added

- Manage built-in and custom themes with `Registry`. Register TOML strings, files, or directories and filter themes by style.
- The optional `wasm` feature exposes colors, palettes, registry queries, contrast checks, and CSS and JSON export to JavaScript.
- Import core types from the crate root. `Color` gained hex formatting via `Display` and methods for checking contrast and blending colors.
- Export CSS and JSON directly with `Palette::to_css()`, `Palette::to_json()`, and `Palette::to_json_value()`.

### Changed

- [**breaking**] `TerminalTheme` now uses typed groups with optional color fields. Replace map indexing such as `theme.base["background"]` with `theme.base.background`.
- [**breaking**] `ContrastViolation` labels changed from `Arc<str>` to `Box<str>`.
- [**breaking**] Registry entries without a `[meta]` section produce the new `PaletteError::MissingMeta`.

### Other

- Added quick-start examples for theme switching and custom presets to the README.

## [0.3.6](https://github.com/jostled-org/palette-core/compare/v0.3.5...v0.3.6) - 2026-02-23

### Other

- Updated the crate keywords to include CSS and ratatui and removed the release workflow's commit message filter.

## [0.3.5](https://github.com/jostled-org/palette-core/compare/v0.3.4...v0.3.5) - 2026-02-23

### Other

- updated README for multi-theme definition
- updated README to define CSS usage

## [0.3.4](https://github.com/jostled-org/palette-core/compare/v0.3.3...v0.3.4) - 2026-02-23

### Added

- Adjust lightness and saturation with `lighten()`, `darken()`, `saturate()`, and `desaturate()`. Rotate hue in degrees with `rotate_hue()` or blend two colors with `manipulation::blend()`.

### Other

- Added README examples for contrast validation, color manipulation, JSON snapshots, and platform overrides.

## [0.3.3](https://github.com/jostled-org/palette-core/compare/v0.3.2...v0.3.3) - 2026-02-23

### Added

- Measure relative luminance and WCAG contrast ratios. Check a color pair with `meets_level()` or find violations across a palette with `validate_palette()` at AA or AAA for normal or large text. (#7)

## [0.3.2](https://github.com/jostled-org/palette-core/compare/v0.3.1...v0.3.2) - 2026-02-23

### Other

- added NOTICE file with upstream attribution

## [0.3.1](https://github.com/jostled-org/palette-core/compare/v0.3.0...v0.3.1) - 2026-02-23

### Added

- Load TOML themes at runtime with `load_preset_file()`. Inherited themes resolve a sibling file first, then a built-in preset. (#6)

## [0.3.0](https://github.com/jostled-org/palette-core/compare/v0.2.1...v0.3.0) - 2026-02-23

### Added

- Export a palette as a JSON string or `serde_json::Value` with the `snapshot` feature.
- Read per-platform foreground and background overrides from `[platform.*]` sections with the `platform` feature.
- Extended egui mappings to cover widget states, window borders, code backgrounds, weak text, selections, links, and the text cursor.

## [0.2.1](https://github.com/jostled-org/palette-core/compare/v0.2.0...v0.2.1) - 2026-02-23

### Other

- update bundled presets list in README

## [0.2.0](https://github.com/jostled-org/palette-core/releases/tag/v0.2.0) - 2026-02-22

### Added

- 18 new theme presets: Ayu (dark/light/mirage), Dracula, Everforest (dark/light), Gruvbox (dark/light), Kanagawa, Monokai, Nord, One (dark/light), Rose Pine (base/dawn/moon), Solarized (dark/light)
- `Display` and `Error` impls for `InvalidHex`

### Fixed

- Panic on non-ASCII hex input in `Color::from_hex`

### Changed

- Preset registry unified via macro (single source of truth)
- egui mapping uses `apply_color!` macro, reducing repetition
- CSS generation writes RGB directly to buffer (no intermediate allocation)
- Shared test helpers extracted to `tests/common.rs`

## [0.1.0](https://crates.io/crates/palette-core/0.1.0) - 2026-02-22

Initial release.

### Added

- TOML-defined palette manifest with 8 sections (base, semantic, diff, surface, typography, syntax, editor, terminal)
- Palette inheritance and manifest merging
- 10 built-in presets (Catppuccin variants, GitHub, Tokyo Night variants)
- CSS custom property export
- egui `Visuals` mapping (feature: `egui`)
- ratatui terminal theme mapping (feature: `terminal`)
- Hex color parsing with `InvalidHex` error type

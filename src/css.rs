use std::fmt::{self, Display, Write};

use crate::{Color, Palette, ResolvedPalette, StyleModifiers};

/// Map a section/field pair to its short CSS custom property name.
///
/// Returns `None` if no explicit name is registered. The test
/// `all_fields_have_explicit_css_names` guarantees every field has a mapping.
pub fn css_name(section: &str, field: &str) -> Option<&'static str> {
    match (section, field) {
        // Core — base (no section prefix)
        ("base", "background") => Some("bg"),
        ("base", "background_dark") => Some("bg-dark"),
        ("base", "background_highlight") => Some("bg-hi"),
        ("base", "foreground") => Some("fg"),
        ("base", "foreground_dark") => Some("fg-dark"),
        ("base", "border") => Some("border"),
        ("base", "border_highlight") => Some("border-hi"),

        // Core — semantic (no section prefix)
        ("semantic", "success") => Some("success"),
        ("semantic", "warning") => Some("warning"),
        ("semantic", "error") => Some("error"),
        ("semantic", "info") => Some("info"),
        ("semantic", "hint") => Some("hint"),

        // Surfaces — ui-
        ("surface", "menu") => Some("ui-menu"),
        ("surface", "sidebar") => Some("ui-sidebar"),
        ("surface", "statusline") => Some("ui-statusline"),
        ("surface", "float") => Some("ui-float"),
        ("surface", "popup") => Some("ui-popup"),
        ("surface", "overlay") => Some("ui-overlay"),
        ("surface", "highlight") => Some("ui-hi"),
        ("surface", "selection") => Some("ui-sel"),
        ("surface", "focus") => Some("ui-focus"),
        ("surface", "search") => Some("ui-search"),

        // Text — text-
        ("typography", "comment") => Some("text-comment"),
        ("typography", "gutter") => Some("text-gutter"),
        ("typography", "line_number") => Some("text-line-num"),
        ("typography", "selection_text") => Some("text-sel"),
        ("typography", "link") => Some("text-link"),
        ("typography", "title") => Some("text-title"),

        // Syntax — syn-
        ("syntax", "keywords") => Some("syn-keyword"),
        ("syntax", "keywords_fn") => Some("syn-keyword-fn"),
        ("syntax", "functions") => Some("syn-fn"),
        ("syntax", "variables") => Some("syn-var"),
        ("syntax", "variables_builtin") => Some("syn-var-builtin"),
        ("syntax", "parameters") => Some("syn-param"),
        ("syntax", "properties") => Some("syn-prop"),
        ("syntax", "types") => Some("syn-type"),
        ("syntax", "types_builtin") => Some("syn-type-builtin"),
        ("syntax", "constants") => Some("syn-const"),
        ("syntax", "numbers") => Some("syn-number"),
        ("syntax", "booleans") => Some("syn-bool"),
        ("syntax", "strings") => Some("syn-string"),
        ("syntax", "strings_doc") => Some("syn-string-doc"),
        ("syntax", "strings_escape") => Some("syn-string-esc"),
        ("syntax", "strings_regex") => Some("syn-string-re"),
        ("syntax", "operators") => Some("syn-op"),
        ("syntax", "punctuation") => Some("syn-punct"),
        ("syntax", "punctuation_bracket") => Some("syn-punct-bracket"),
        ("syntax", "annotations") => Some("syn-annotation"),
        ("syntax", "attributes") => Some("syn-attr"),
        ("syntax", "constructor") => Some("syn-ctor"),
        ("syntax", "tag") => Some("syn-tag"),
        ("syntax", "tag_delimiter") => Some("syn-tag-delim"),
        ("syntax", "tag_attribute") => Some("syn-tag-attr"),
        ("syntax", "comments") => Some("syn-comment"),
        ("syntax", "keywords_control") => Some("syn-keyword-ctrl"),
        ("syntax", "keywords_import") => Some("syn-keyword-import"),
        ("syntax", "keywords_operator") => Some("syn-keyword-op"),
        ("syntax", "functions_builtin") => Some("syn-fn-builtin"),
        ("syntax", "functions_method") => Some("syn-fn-method"),
        ("syntax", "functions_macro") => Some("syn-fn-macro"),
        ("syntax", "modules") => Some("syn-module"),
        ("syntax", "labels") => Some("syn-label"),
        ("syntax", "punctuation_special") => Some("syn-punct-special"),
        ("syntax", "comments_doc") => Some("syn-comment-doc"),
        ("syntax", "constants_char") => Some("syn-const-char"),
        ("syntax", "attributes_builtin") => Some("syn-attr-builtin"),

        // Editor — ed-
        ("editor", "cursor") => Some("ed-cursor"),
        ("editor", "cursor_text") => Some("ed-cursor-text"),
        ("editor", "match_paren") => Some("ed-match-paren"),
        ("editor", "selection_bg") => Some("ed-sel-bg"),
        ("editor", "selection_fg") => Some("ed-sel-fg"),
        ("editor", "inlay_hint_bg") => Some("ed-hint-bg"),
        ("editor", "inlay_hint_fg") => Some("ed-hint-fg"),
        ("editor", "search_bg") => Some("ed-search-bg"),
        ("editor", "search_fg") => Some("ed-search-fg"),
        ("editor", "diagnostic_error") => Some("ed-diag-error"),
        ("editor", "diagnostic_warn") => Some("ed-diag-warn"),
        ("editor", "diagnostic_info") => Some("ed-diag-info"),
        ("editor", "diagnostic_hint") => Some("ed-diag-hint"),
        ("editor", "diagnostic_underline_error") => Some("ed-diag-ul-error"),
        ("editor", "diagnostic_underline_warn") => Some("ed-diag-ul-warn"),
        ("editor", "diagnostic_underline_info") => Some("ed-diag-ul-info"),
        ("editor", "diagnostic_underline_hint") => Some("ed-diag-ul-hint"),

        // Diff — diff-
        ("diff", "added") => Some("diff-added"),
        ("diff", "added_bg") => Some("diff-added-bg"),
        ("diff", "added_fg") => Some("diff-added-fg"),
        ("diff", "modified") => Some("diff-modified"),
        ("diff", "modified_bg") => Some("diff-modified-bg"),
        ("diff", "modified_fg") => Some("diff-modified-fg"),
        ("diff", "removed") => Some("diff-removed"),
        ("diff", "removed_bg") => Some("diff-removed-bg"),
        ("diff", "removed_fg") => Some("diff-removed-fg"),
        ("diff", "text_bg") => Some("diff-text-bg"),
        ("diff", "ignored") => Some("diff-ignored"),

        // ANSI — ansi-
        ("terminal", "black") => Some("ansi-black"),
        ("terminal", "red") => Some("ansi-red"),
        ("terminal", "green") => Some("ansi-green"),
        ("terminal", "yellow") => Some("ansi-yellow"),
        ("terminal", "blue") => Some("ansi-blue"),
        ("terminal", "magenta") => Some("ansi-magenta"),
        ("terminal", "cyan") => Some("ansi-cyan"),
        ("terminal", "white") => Some("ansi-white"),
        ("terminal", "bright_black") => Some("ansi-bright-black"),
        ("terminal", "bright_red") => Some("ansi-bright-red"),
        ("terminal", "bright_green") => Some("ansi-bright-green"),
        ("terminal", "bright_yellow") => Some("ansi-bright-yellow"),
        ("terminal", "bright_blue") => Some("ansi-bright-blue"),
        ("terminal", "bright_magenta") => Some("ansi-bright-magenta"),
        ("terminal", "bright_cyan") => Some("ansi-bright-cyan"),
        ("terminal", "bright_white") => Some("ansi-bright-white"),

        _ => None,
    }
}

/// Write a single CSS custom property declaration.
fn write_property(out: &mut String, prefix: Option<&str>, slot: impl Display, value: impl Display) {
    // String::write_fmt is infallible
    let _ = match prefix {
        Some(p) => writeln!(out, "  --{p}-{slot}: {value};"),
        None => writeln!(out, "  --{slot}: {value};"),
    };
}

fn write_section<'a>(
    out: &mut String,
    prefix: Option<&str>,
    section: &str,
    slots: impl Iterator<Item = (&'static str, &'a Color)>,
) {
    for (field, color) in slots {
        let slot = css_name(section, field).unwrap_or(field);
        write_property(out, prefix, slot, color);
    }
}

fn write_style_section<'a>(
    out: &mut String,
    prefix: Option<&str>,
    styles: impl Iterator<Item = (&'static str, &'a StyleModifiers)>,
) {
    for (field, style) in styles.filter(|(_, style)| !style.is_empty()) {
        let slot = css_name("syntax", field).unwrap_or(field);
        write_property(out, prefix, format_args!("{slot}-style"), style);
    }
}

/// Escape arbitrary TOML keys inside an already-started CSS identifier.
struct GradientName<'a>(&'a str);

impl Display for GradientName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("gradient-")?;
        for ch in self.0.chars() {
            match ch {
                '-' | '_' | '0'..='9' | 'A'..='Z' | 'a'..='z' | '\u{80}'.. => f.write_char(ch)?,
                '\0' => f.write_char('\u{FFFD}')?,
                // Terminate each hex escape even when another hex digit follows.
                _ => write!(f, "\\{:X} ", u32::from(ch))?,
            }
        }
        Ok(())
    }
}

impl Palette {
    fn write_gradients(&self, out: &mut String, prefix: Option<&str>) {
        if !self.gradients.is_empty() {
            self.resolve().write_gradients(out, prefix);
        }
    }
}

impl ResolvedPalette {
    fn write_gradients(&self, out: &mut String, prefix: Option<&str>) {
        for (name, gradient) in self.gradients() {
            write_property(out, prefix, GradientName(name), gradient.to_css());
        }
    }
}

// Keep section order and property names identical for both slot iterators.
macro_rules! impl_css_export {
    ($ty:ident, $slots:ident, $description:literal) => {
        impl $ty {
            /// Complete CSS block with `:root` selector and no prefix.
            ///
            #[doc = $description]
            pub fn to_css(&self) -> String {
                self.to_css_scoped(":root", None)
            }

            /// Like [`to_css`](Self::to_css) with a custom selector and optional prefix.
            /// The selector and prefix are inserted verbatim.
            pub fn to_css_scoped(&self, selector: &str, prefix: Option<&str>) -> String {
                let mut out = String::with_capacity(1024);
                let _ = writeln!(out, "{selector} {{");
                self.write_declarations(&mut out, prefix);
                out.push_str("}\n");
                out
            }

            fn write_declarations(&self, out: &mut String, prefix: Option<&str>) {
                write_section(out, prefix, "base", self.base.$slots());
                write_section(out, prefix, "semantic", self.semantic.$slots());
                write_section(out, prefix, "diff", self.diff.$slots());
                write_section(out, prefix, "surface", self.surface.$slots());
                write_section(out, prefix, "typography", self.typography.$slots());
                write_section(out, prefix, "syntax", self.syntax.$slots());
                write_section(out, prefix, "editor", self.editor.$slots());
                write_section(out, prefix, "terminal", self.terminal.$slots());
                write_style_section(out, prefix, self.syntax_style.$slots());
                self.write_gradients(out, prefix);
            }
        }
    };
}

impl_css_export!(
    Palette,
    populated_slots,
    "Exports populated colors and nonempty styles. Named gradient stops use [`Palette::resolve`] defaults."
);
impl_css_export!(
    ResolvedPalette,
    all_slots,
    "Exports every color, including contrast adjustments, nonempty styles and stored named gradients."
);

/// Bare declarations from [`Palette::to_css_scoped`] without a selector block.
pub fn to_css_custom_properties(palette: &Palette, prefix: Option<&str>) -> String {
    let mut out = String::with_capacity(1024);
    palette.write_declarations(&mut out, prefix);
    out
}

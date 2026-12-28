# CSS variables reference

Use `palette.to_css()` for partial overrides. It emits only populated colors and nonempty styles, plus named gradients. Use `palette.resolve().to_css()` for a complete theme with fallback colors and inherited styles. Both support `to_css_scoped`, which inserts the caller's selector and prefix verbatim.

```rust
let css = palette.to_css();                              // --bg, --fg, --error
let css = palette.to_css_scoped(":root", Some("app"));   // --app-bg, --app-fg, --app-error
```

## When to use a prefix

Skip it if palette-core is the only system generating CSS variables — the common case.

Use a prefix when another library also defines bare names like `--bg` or `--error`, or when multiple palette-core instances coexist on the same page:

```css
/* Two palette-core instances (e.g. split-pane editor) */
.pane-left  { --left-bg: #1A1B26; }
.pane-right { --right-bg: #FAFAFA; }
```

## Variable names

Brackets mark the optional prefix. Color values use hex (`#RRGGBB`).

### Named gradients

Each `[gradient.sky]` definition produces a `--gradient-sky` property. With the prefix `app`, use it like this.

```css
:root {
    --app-gradient-sky: linear-gradient(in oklch, #101820, #4FB3D9);
}
.banner { background-image: var(--app-gradient-sky); }
```

The exporter escapes punctuation and whitespace in names as CSS identifiers. For example, `night sky` becomes `--gradient-night\20 sky`.

When a stop references an unset color, partial export uses the same fallback as `Palette::resolve()` for that stop. The unset color stays absent from the declarations. Resolved export uses the stored gradients, including any custom fallback supplied to `resolve_with()`. Contrast correction changes foreground properties and leaves previously resolved gradient stops intact.

### Core (no section prefix)

```
--[prefix-]bg              background
--[prefix-]bg-dark         dark/alt background
--[prefix-]bg-hi           highlighted background
--[prefix-]fg              foreground text
--[prefix-]fg-dark         muted text
--[prefix-]border          border
--[prefix-]border-hi       focused/active border
--[prefix-]success         success state
--[prefix-]warning         warning state
--[prefix-]error           error state
--[prefix-]info            informational
--[prefix-]hint            hint/subtle
```

### Surfaces: `--[prefix-]ui-{name}`

```
menu sidebar statusline float popup overlay hi sel focus search
```

### Text: `--[prefix-]text-{name}`

```
comment gutter line-num sel link title
```

### Syntax: `--[prefix-]syn-{name}`

```
keyword keyword-fn keyword-ctrl keyword-import keyword-op
fn fn-builtin fn-method fn-macro
var var-builtin param prop
type type-builtin
const const-char number bool
string string-doc string-esc string-re
op punct punct-bracket punct-special
annotation attr attr-builtin ctor module label
tag tag-delim tag-attr comment comment-doc
```

### Syntax styles: `--[prefix-]syn-{name}-style`

Non-empty style modifiers emit a `-style` variable alongside the color. Values are space-separated: `bold`, `italic`, `underline`, or combinations like `bold italic`.

```
--syn-keyword-style: italic;
--syn-comment-doc-style: bold italic;
```

Only populated, non-empty style slots are emitted.

### Editor: `--[prefix-]ed-{name}`

```
cursor cursor-text match-paren sel-bg sel-fg hint-bg hint-fg
search-bg search-fg diag-error diag-warn diag-info diag-hint
diag-ul-error diag-ul-warn diag-ul-info diag-ul-hint
```

### Diff: `--[prefix-]diff-{name}`

```
added added-bg added-fg modified modified-bg modified-fg
removed removed-bg removed-fg text-bg ignored
```

### ANSI: `--[prefix-]ansi-{color}`

```
black red green yellow blue magenta cyan white
bright-black bright-red bright-green bright-yellow
bright-blue bright-magenta bright-cyan bright-white
```

## Usage example

```css
.editor {
    background: var(--bg);
    color: var(--fg);
    border: 1px solid var(--border);
}
.error { color: var(--error); }
.keyword { color: var(--syn-keyword); }
.comment { color: var(--text-comment); }
.diagnostic {
    border-bottom: 2px wavy var(--ed-diag-ul-error);
}
```

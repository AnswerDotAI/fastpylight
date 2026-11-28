---
title: API
description: Tree-sitter syntax highlighting, language detection, and Neovim theme CSS
module: fastpylight
---

`fastpylight` wraps Lumis, a Rust Tree-sitter syntax highlighter with Neovim color themes. Language names, token scopes, and theme names follow Lumis.

## Highlighting

Choose between three output formats depending on where highlighting runs:

- `highlight` returns `<hl-code toks='...'><pre><code>...</code></pre></hl-code>` with UTF-16 code-unit ranges for the browser CSS Highlight API.
- `highlight_spans` returns static HTML `<pre><code><span class="hl-...">...</span></code></pre>` markup.
- `tokenize` returns raw `(start, end, scope)` byte-offset tuples for custom renderers.

```python
code = "def add(x, y):\n    return x + y\n"
html = highlight(code, "python")
spans = highlight_spans(code, "python")
toks = tokenize(code, "python")
```

{{< doc highlight >}}

{{< doc highlight_spans >}}

{{< doc tokenize >}}

For browser pages using `highlight`, `component_js()` returns the `<hl-code>` custom element script that registers `toks` ranges with `CSS.highlights` on connect and cleans them up on disconnect.

{{< doc component_js >}}

## Languages

`highlight`, `highlight_spans`, and `tokenize` require an exact Lumis language name and raise `ValueError` for unknown names. Pass `"plaintext"` for unhighlighted output, or call `guess` to detect a language from source code and an optional name, extension, or filename hint.

```python
lang = guess("fn main() {}", "rs")  # 'rust'
highlight("fn main() {}", lang)
```

{{< doc languages >}}

{{< doc guess >}}

## Themes

`theme_css` generates CSS rules for either `::highlight(...)` (for `highlight`) or span classes (when `selector` or `class_prefix` is supplied for `highlight_spans`). `theme_colors` returns the raw scope-to-style mapping.

```python
"github_light" in themes()
css = theme_css("github_light", "pre code")
```

{{< doc themes >}}

{{< doc theme_css >}}

{{< doc theme_colors >}}

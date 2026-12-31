r"""Tree-sitter syntax highlighting, language detection, and Neovim color themes powered by Lumis.

Language names, token scopes, and theme names follow Lumis. Highlighting and theme functions raise `ValueError` for unknown language or theme names (pass `"plaintext"` for unhighlighted output).

```{python}
code = "def add(x, y):\n    return x + y\n"
assert "<hl-code" in highlight(code, "python")
assert "<span " in highlight_spans(code, "python")
assert tokenize(code, "python")
assert segments(code, "python")
assert guess("fn main() {}", "rs") == "rust"
assert "pre code" in theme_css("github_light", "pre code")
```
"""
# - title: API

from ._core import __version__

__all__ = [
    "__version__",
    "highlight", "highlight_ranges", "highlight_spans", "highlighted_inner", "segments", "tokenize", "component_js",
    "languages", "guess",
    "themes", "theme_css", "theme_colors",
]


"""## Highlighting

Choose `highlight` for browser CSS Highlight API `<hl-code>` markup, `highlight_spans` for static `<span class="hl-...">` HTML, `segments` for full-coverage `(text, scope)` text runs, or `tokenize` for raw `(start, end, scope)` byte-offset tuples.

To supply your own `<pre><code>` markup, use `highlighted_inner` for the spans inside `<code>` or `highlight_ranges` for the JSON in `<hl-code toks='...'>`.
"""

from ._core import highlight, highlight_ranges, highlight_spans, highlighted_inner, segments, tokenize


def component_js() -> str: # JavaScript source defining the `<hl-code>` custom element
    "Return the `<hl-code>` custom element script that registers `toks` ranges with `CSS.highlights` on connect and cleans them up on disconnect."
    return r"""class HlCode extends HTMLElement {
  connectedCallback(){
    if(!CSS.highlights) return;
    setTimeout(() => {
      const d=this.getAttribute('toks'); if(!d) return;
      const tn=this.querySelector('code').firstChild, toks=JSON.parse(d);
      this._ranges=[];
      toks.forEach(([s,e,k])=>{
        const r=new Range(); r.setStart(tn,s); r.setEnd(tn,e);
        const h=CSS.highlights.get(k)||new Highlight();
        h.add(r); CSS.highlights.set(k,h);
        this._ranges.push([r,k]);
      });
      this.removeAttribute('toks');
    }, 0);
  }
  disconnectedCallback(){
    if(!this._ranges) return;
    this._ranges.forEach(([r,k])=>{
      const h=CSS.highlights.get(k); if(h) h.delete(r);
    });
    this._ranges=null;
  }
}
if(!customElements.get('hl-code')) customElements.define('hl-code',HlCode);"""


"""## Languages

Pass `"plaintext"` for unhighlighted output, or call `guess` to detect a Lumis language name from source code and an optional name, extension, or filename hint.

```python
assert guess("fn main() {}", "rs") == "rust"
```
"""

from ._core import languages, guess


"""## Themes

Use `theme_css` for `::highlight(...)` or span-class CSS rules, and `theme_colors` for the raw scope-to-style dictionary.

```python
assert "github_light" in themes()
assert "pre code" in theme_css("github_light", "pre code")
```
"""

from ._core import themes, theme_css, theme_colors

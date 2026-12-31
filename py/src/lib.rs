//! pyo3 bindings for the `fastpylight` Python package.

use fastpylight::{DEFAULT_CLASS_PREFIX, HighlightError, UnderlineStyle};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyString;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Run a pure-Rust step. A `HighlightError` raises `ValueError`. A panic raises a clean `RuntimeError` instead of pyo3's `BaseException`-derived `PanicException`.
fn guard<T>(what: &str, f: impl FnOnce() -> Result<T, HighlightError>) -> PyResult<T> {
    catch_unwind(AssertUnwindSafe(f))
        .map_err(|_| PyRuntimeError::new_err(format!("internal error in fastpylight while {what} (this is a bug, please report it)")))?
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

/// Tokenize `code` in `lang` into `(start, end, scope)` byte-offset tuples.
#[pyfunction]
fn tokenize(code: &str, lang: &str) -> PyResult<Vec<(usize, usize, String)>> {
    Ok(guard("tokenizing", || fastpylight::tokenize(code, lang))?.into_iter().map(|tok| (tok.start, tok.end, tok.kind)).collect())
}

/// Split `code` in `lang` into full-coverage `(text, scope)` runs (`scope` is `None` for plain gaps).
#[pyfunction]
fn segments<'py>(py: Python<'py>, code: &str, lang: &str) -> PyResult<Vec<(Bound<'py, PyString>, Option<String>)>> {
    Ok(guard("tokenizing", || fastpylight::segments(code, lang))?.into_iter().map(|(text, scope)| (PyString::new(py, text), scope)).collect())
}

/// Highlight `code` in `lang` as `<hl-code toks='...'>` HTML with UTF-16 code-unit ranges for the browser CSS Highlight API.
#[pyfunction]
fn highlight(code: &str, lang: &str) -> PyResult<String> { guard("highlighting", || fastpylight::highlight_component(code, lang)) }

/// Highlight `code` in `lang` as static `<pre><code><span class="...">` HTML using `class_prefix` (default `"hl-"`).
#[pyfunction]
#[pyo3(signature = (code, lang, class_prefix=None))]
fn highlight_spans(code: &str, lang: &str, class_prefix: Option<&str>) -> PyResult<String> {
    guard("highlighting", || fastpylight::highlight_spans(code, lang, class_prefix.unwrap_or(DEFAULT_CLASS_PREFIX)))
}

/// Highlight `code` in `lang` as inner HTML for an existing `<code>` element using `class_prefix` (default `"hl-"`).
#[pyfunction]
#[pyo3(signature = (code, lang, class_prefix=None))]
fn highlighted_inner(code: &str, lang: &str, class_prefix: Option<&str>) -> PyResult<String> {
    guard("highlighting", || fastpylight::highlighted_inner(code, lang, class_prefix.unwrap_or(DEFAULT_CLASS_PREFIX)))
}

/// Return the JSON for the `toks` attribute of `<hl-code>`: `[start, end, CSS name]` triples in UTF-16 code units.
#[pyfunction]
fn highlight_ranges(code: &str, lang: &str) -> PyResult<String> { guard("highlighting", || fastpylight::highlight_ranges(code, lang)) }

/// Return all supported Lumis language names.
#[pyfunction]
fn languages() -> Vec<&'static str> { fastpylight::languages() }

/// Guess a Lumis language name from source `code` and an optional language name, extension, or filename hint `lang`.
#[pyfunction]
#[pyo3(signature = (code, lang=None))]
fn guess(code: &str, lang: Option<&str>) -> PyResult<&'static str> { guard("guessing language", || Ok(fastpylight::guess(lang, code))) }

/// Generate CSS rules for `theme` targeting `::highlight(...)` (when `selector` and `class_prefix` are omitted) or span classes under `selector` with `class_prefix` (default `"hl-"`).
#[pyfunction]
#[pyo3(signature = (theme, selector=None, class_prefix=None))]
fn theme_css(theme: &str, selector: Option<&str>, class_prefix: Option<&str>) -> PyResult<String> {
    guard("building theme css", || fastpylight::theme_css(theme, selector, class_prefix))
}

/// One scope's style, as a Python dict.
#[derive(IntoPyObject)]
struct ScopeStyle { fg: Option<String>, bg: Option<String>, bold: bool, italic: bool, underline: Option<&'static str>, strikethrough: bool }

/// Return a mapping of highlight scope names to style dicts (`fg`, `bg`, `bold`, `italic`, `underline`, `strikethrough`) for `theme`.
#[pyfunction]
fn theme_colors(theme: &str) -> PyResult<BTreeMap<String, ScopeStyle>> {
    let theme = guard("reading theme colors", || fastpylight::theme(theme))?;
    Ok(theme.highlights.into_iter().map(|(scope, style)| {
        let underline = match style.text_decoration.underline {
            UnderlineStyle::None => None, UnderlineStyle::Solid => Some("solid"), UnderlineStyle::Wavy => Some("wavy"),
            UnderlineStyle::Double => Some("double"), UnderlineStyle::Dotted => Some("dotted"), UnderlineStyle::Dashed => Some("dashed")
        };
        (scope, ScopeStyle { fg: style.fg, bg: style.bg, bold: style.bold, italic: style.italic, underline, strikethrough: style.text_decoration.strikethrough }
        )
    }).collect())
}

/// Return all available Lumis theme names.
#[pyfunction]
fn themes() -> Vec<&'static str> { fastpylight::themes() }

#[pymodule]
mod _core {
    #[pymodule_export]
    use super::{guess, highlight, highlight_ranges, highlight_spans, highlighted_inner, languages, segments, theme_colors, theme_css, themes, tokenize};
    #[allow(non_upper_case_globals)] #[pymodule_export] const __version__: &str = env!("CARGO_PKG_VERSION");
}

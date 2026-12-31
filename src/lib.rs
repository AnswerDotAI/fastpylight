use lumis::highlight::highlight_iter;
use lumis::languages::Language;
use lumis::themes as lumis_themes;
pub use lumis::themes::{Theme, UnderlineStyle};
use std::fmt::Write;
use thiserror::Error;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token { pub start: usize, pub end: usize, pub kind: String }

#[derive(Debug, Error)]
pub enum HighlightError {
    #[error("unknown language: {0}")] UnknownLanguage(String), #[error("highlight error: {0}")] Highlight(String),
    #[error("theme parse error: {0}")] Theme(String)
}

fn parse_lang(lang: &str) -> Result<Language, HighlightError> {
    // `PlainText` has no `FromStr` alias in lumis, so its `id_name` can't be
    // parsed; special-case it so the requested-language path can select it.
    if lang.eq_ignore_ascii_case(Language::PlainText.id_name()) { return Ok(Language::PlainText); }
    lang.parse::<Language>().map_err(|_| HighlightError::UnknownLanguage(lang.to_string()))
}

pub fn guess(lang: Option<&str>, code: &str) -> &'static str { Language::guess(lang, code).id_name() }

pub fn tokenize(code: &str, lang: &str) -> Result<Vec<Token>, HighlightError> {
    let language = parse_lang(lang)?;
    let host_md = matches!(language, Language::Markdown | Language::MarkdownInline);
    let mut toks: Vec<Token> = Vec::new();
    highlight_iter(code, language, None, |_, tok_lang, range, scope, _| -> Result<(), std::fmt::Error> {
        // Markdown is quotation: injected-language tokens (fence bodies, raw HTML)
        // flatten to the base markup.raw.block scope instead of impersonating the
        // embedded language; markdown's own structure keeps its scopes.
        let foreign = host_md && !matches!(tok_lang, Language::Markdown | Language::MarkdownInline);
        let scope = if foreign { "markup.raw.block" } else { scope };
        if scope.is_empty() || range.is_empty() { return Ok(()); }
        if host_md && let Some(last) = toks.last_mut() && last.kind == scope && last.end >= range.start { last.end = last.end.max(range.end); return Ok(()); }
        toks.push(Token { start: range.start, end: range.end, kind: scope.to_string() });
        Ok(())
    }).map_err(|e| HighlightError::Highlight(e.to_string()))?;
    toks.sort_by_key(|tok| (tok.start, tok.end));
    Ok(toks)
}

fn css_name(scope: &str) -> String { scope.replace('.', "-") }

pub const DEFAULT_CLASS_PREFIX: &str = "hl-";

/// Split `code` in `lang` into full-coverage `(text, scope)` runs (`None` for plain gaps).
pub fn segments<'a>(code: &'a str, lang: &str) -> Result<Vec<(&'a str, Option<String>)>, HighlightError> {
    let (mut out, mut pos) = (Vec::new(), 0);
    for tok in tokenize(code, lang)? {
        let invalid = || HighlightError::Highlight(format!("invalid token range: {}..{}", tok.start, tok.end));
        let gap = code.get(pos..tok.start).ok_or_else(invalid)?;
        if !gap.is_empty() { out.push((gap, None)); }
        out.push((code.get(tok.start..tok.end).ok_or_else(invalid)?, Some(tok.kind)));
        pos = tok.end;
    }
    if pos < code.len() { out.push((&code[pos..], None)); }
    Ok(out)
}

pub fn write_highlighted_inner(code: &str, lang: &str, class_prefix: &str, out: &mut String) -> Result<(), HighlightError> {
    for (text, scope) in segments(code, lang)? {
        let escaped = lumis::html::escape(text);
        match scope {
            Some(scope) => write!(out, r#"<span class="{class_prefix}{}">{escaped}</span>"#, css_name(&scope)).unwrap(), None => out.push_str(&escaped)
        }
    }
    Ok(())
}

pub fn highlighted_inner(code: &str, lang: &str, class_prefix: &str) -> Result<String, HighlightError> {
    let mut out = String::with_capacity(code.len() * 2);
    write_highlighted_inner(code, lang, class_prefix, &mut out)?;
    Ok(out)
}

pub fn highlight_spans(code: &str, lang: &str, class_prefix: &str) -> Result<String, HighlightError> {
    Ok(format!("<pre><code>{}</code></pre>", highlighted_inner(code, lang, class_prefix)?))
}

fn byte_to_utf16_table(s: &str) -> Vec<usize> {
    let mut table = vec![0usize; s.len() + 1];
    let mut utf16_idx = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        table[byte_idx] = utf16_idx;
        utf16_idx += ch.len_utf16();
    }
    table[s.len()] = utf16_idx;
    table
}

/// A JSON array of `[start, end, CSS name]` triples in UTF-16 code units for the CSS Highlight API.
pub fn highlight_ranges(code: &str, lang: &str) -> Result<String, HighlightError> {
    let toks = tokenize(code, lang)?;
    let b2c = byte_to_utf16_table(code);
    let mut out = String::with_capacity(code.len() * 2);
    out.push('[');
    for (i, tok) in toks.iter().enumerate() {
        if i > 0 { out.push(','); }
        write!(out, r#"[{},{},"{}"]"#, b2c[tok.start], b2c[tok.end], css_name(&tok.kind)).unwrap();
    }
    out.push(']');
    Ok(out)
}

pub fn highlight_component(code: &str, lang: &str) -> Result<String, HighlightError> {
    let toks = highlight_ranges(code, lang)?;
    Ok(format!("<hl-code toks='{toks}'><pre><code>{}</code></pre></hl-code>", lumis::html::escape(code)))
}

pub fn languages() -> Vec<&'static str> { Language::iter().map(|language| language.id_name()).collect() }

/// The Lumis theme called `name`.
pub fn theme(name: &str) -> Result<Theme, HighlightError> { lumis_themes::get(name).map_err(|e| HighlightError::Theme(e.to_string())) }

pub fn theme_css(theme: &str, selector: Option<&str>, class_prefix: Option<&str>) -> Result<String, HighlightError> {
    let prefix = match (selector, class_prefix) {
        (None, None) => None, (sel, pfx) => Some((sel.map(str::trim).filter(|s| !s.is_empty()), pfx.unwrap_or(DEFAULT_CLASS_PREFIX)))
    };
    let mut out = String::with_capacity(4096);
    for (scope, style) in &self::theme(theme)?.highlights {
        if scope == "normal" { continue; }
        let css = style.css(" ");
        if css.is_empty() { continue; }
        let scope = css_name(scope);
        match prefix {
            None => writeln!(out, "::highlight({scope}) {{ {css} }}").unwrap(), Some((None, pfx)) => writeln!(out, ".{pfx}{scope} {{ {css} }}").unwrap(),
            Some((Some(sel), pfx)) => writeln!(out, "{sel} .{pfx}{scope} {{ {css} }}").unwrap()
        }
    }
    Ok(out)
}

pub fn themes() -> Vec<&'static str> {
    let mut names: Vec<_> = lumis_themes::available_themes().map(|theme| theme.name.as_str()).collect();
    names.sort_unstable();
    names
}

use comrak::adapters::{SyntaxHighlightMeta, SyntaxHighlighterAdapter};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::{self, Write};
use syntect::easy::ScopeRangeIterator;
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};
use syntect::util::LinesWithEndings;

pub struct Highlighter {
    syntaxes: SyntaxSet,
}

impl Highlighter {
    pub fn new() -> Self {
        Self {
            syntaxes: SyntaxSet::load_defaults_newlines(),
        }
    }
}

impl SyntaxHighlighterAdapter for Highlighter {
    fn write_highlighted(
        &self,
        output: &mut dyn Write,
        highlight: &SyntaxHighlightMeta<'_>,
    ) -> fmt::Result {
        let syntax = self
            .syntaxes
            .find_syntax_by_token(highlight.lang)
            .unwrap_or_else(|| self.syntaxes.find_syntax_plain_text());
        let mut state = ParseState::new(syntax);
        let mut scopes = ScopeStack::new();
        let mut spans = Spans { output, open: None };

        for line in LinesWithEndings::from(highlight.code) {
            let ops = state
                .parse_line(line, &self.syntaxes)
                .map_err(|_| fmt::Error)?;
            for (range, op) in ScopeRangeIterator::new(&ops, line) {
                scopes.apply(op).map_err(|_| fmt::Error)?;
                let text = &line[range];
                match token_class(&scopes, text) {
                    None if syntax.name == "Rust" => {
                        for word in split_words(text) {
                            spans.write(word, rust_word_class(word))?;
                        }
                    }
                    class => spans.write(text, class)?,
                }
            }
        }
        spans.close()
    }

    fn write_pre_tag(
        &self,
        output: &mut dyn Write,
        _: &SyntaxHighlightMeta<'_>,
        _: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        output.write_str("<pre tabindex=\"0\">")
    }

    fn write_code_tag(
        &self,
        output: &mut dyn Write,
        _: &SyntaxHighlightMeta<'_>,
        _: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        output.write_str("<code>")
    }
}

struct Spans<'a> {
    output: &'a mut dyn Write,
    open: Option<&'static str>,
}

impl Spans<'_> {
    fn write(&mut self, text: &str, class: Option<&'static str>) -> fmt::Result {
        if text.is_empty() {
            return Ok(());
        }
        if class != self.open {
            self.close()?;
            if let Some(class) = class {
                write!(self.output, "<span class=\"{class}\">")?;
            }
            self.open = class;
        }
        comrak::html::escape(self.output, text)
    }

    fn close(&mut self) -> fmt::Result {
        match self.open.take() {
            Some(_) => self.output.write_str("</span>"),
            None => Ok(()),
        }
    }
}

fn rust_word_class(word: &str) -> Option<&'static str> {
    match word {
        "async" | "await" | "dyn" => Some("tok-keyword"),
        _ if word.starts_with(|c: char| c.is_ascii_uppercase()) => Some("tok-type"),
        _ => None,
    }
}

fn split_words(text: &str) -> impl Iterator<Item = &str> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.split_inclusive(move |c| !is_word(c))
        .flat_map(move |part| {
            let end = part.trim_end_matches(|c| !is_word(c)).len();
            let (word, separator) = part.split_at(end);
            [word, separator]
        })
}

fn token_class(scopes: &ScopeStack, text: &str) -> Option<&'static str> {
    scopes.as_slice().iter().rev().find_map(|scope| {
        let scope = scope.build_string();
        let is = |prefix: &str| scope.starts_with(prefix);

        if is("comment") {
            Some("tok-comment")
        } else if is("string") {
            Some("tok-string")
        } else if is("entity.name.type")
            || is("entity.name.struct")
            || is("entity.name.enum")
            || is("entity.name.trait")
            || is("entity.name.impl")
            || is("entity.other.attribute-name")
            || is("support.type")
            || is("variable.parameter.option")
            || is("storage.modifier.lifetime")
            || (scope == "storage.type.rust"
                && !matches!(text, "let" | "type" | "const" | "static"))
        {
            Some("tok-type")
        } else if (is("keyword") && text.starts_with(char::is_alphabetic))
            || is("storage")
            || is("entity.name.tag")
            || is("variable.function.shell")
        {
            Some("tok-keyword")
        } else {
            None
        }
    })
}

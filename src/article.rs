use crate::Result;
use crate::highlight::Highlighter;
use comrak::options::Plugins;
use comrak::{Options, markdown_to_html_with_plugins};
use std::fs;
use std::path::Path;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub struct Article {
    pub title: String,
    pub description: String,
    pub date: String,
    pub slug: String,
    pub body: String,
}

impl Article {
    fn parse(source: &str, highlighter: &Highlighter) -> Result<Self> {
        let source = source.replace("\r\n", "\n");
        let (header, body) = source
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .ok_or("front matter must be enclosed in --- lines")?;

        let title = field(header, "title")?;
        let date = field(header, "date")?;
        display_date(&date)?;

        Ok(Self {
            slug: slugify(&title),
            description: field(header, "description")?,
            body: render_markdown(body, highlighter),
            title,
            date,
        })
    }

    pub fn display_date(&self) -> Result<String> {
        display_date(&self.date)
    }
}

pub fn load_all(dir: &Path) -> Result<Vec<Article>> {
    let highlighter = Highlighter::new();
    let mut articles: Vec<Article> = Vec::new();

    for entry in fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let article = fs::read_to_string(&path)
            .map_err(Into::into)
            .and_then(|source| Article::parse(&source, &highlighter))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if articles.iter().any(|other| other.slug == article.slug) {
            return Err(format!("{}: duplicate slug {}", path.display(), article.slug).into());
        }
        articles.push(article);
    }

    articles.sort_by(|a, b| (&b.date, &b.slug).cmp(&(&a.date, &a.slug)));
    Ok(articles)
}

fn field(header: &str, name: &str) -> Result<String> {
    let value = header
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| value.trim())
        .unwrap_or_default();
    let value = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value);

    if value.is_empty() {
        return Err(format!("front matter is missing `{name}`").into());
    }
    Ok(value.to_owned())
}

fn display_date(date: &str) -> Result<String> {
    parse_date(date)
        .map(|(year, month, day)| format!("{month} {day}, {year}"))
        .ok_or_else(|| format!("`{date}` is not a YYYY-MM-DD date").into())
}

fn parse_date(date: &str) -> Option<(&str, &str, &str)> {
    let mut parts = date.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let numeric = date.bytes().all(|b| b.is_ascii_digit() || b == b'-');
    if !numeric || (year.len(), month.len(), day.len()) != (4, 2, 2) || parts.next().is_some() {
        return None;
    }
    let month_number = month.parse::<usize>().ok()?;
    let leap = year.parse::<u16>().ok().is_some_and(is_leap);
    let days = match month_number {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=days).contains(&day.parse::<u8>().ok()?) {
        return None;
    }
    let month = MONTHS.get(month_number.checked_sub(1)?)?;
    Some((year, month, day))
}

fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn render_markdown(markdown: &str, highlighter: &Highlighter) -> String {
    let mut options = Options::default();
    options.extension.block_directive = true;

    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(highlighter);

    markdown_to_html_with_plugins(markdown, &options, &plugins)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter() {
        let highlighter = Highlighter::new();
        let valid = "---\ntitle: \"A: b\"\ndescription: d\ndate: 2025-09-02\n---\n\nx\n---\ny\n";

        for source in [valid.to_owned(), valid.replace('\n', "\r\n")] {
            let article = Article::parse(&source, &highlighter).unwrap();
            assert_eq!(article.title, "A: b");
            assert_eq!(article.slug, "a-b");
            assert_eq!(article.display_date().unwrap(), "Sep 02, 2025");
            assert!(article.body.contains('y') && !article.body.contains("title"));
        }

        for (from, to, message) in [
            ("---\ntitle", "title", "enclosed"),
            ("\n---\n\nx\n---\n", "\n", "enclosed"),
            ("title", "name", "`title`"),
            ("description: d", "description: \"\"", "`description`"),
            ("2025-09-02", "Sep 02, 2025", "YYYY-MM-DD"),
            ("2025-09-02", "2025-13-02", "YYYY-MM-DD"),
            ("2025-09-02", "2025-02-29", "YYYY-MM-DD"),
        ] {
            let error = Article::parse(&valid.replacen(from, to, 1), &highlighter)
                .err()
                .unwrap_or_else(|| panic!("{from} -> {to} must be rejected"));
            assert!(error.to_string().contains(message), "{error}");
        }
    }
}

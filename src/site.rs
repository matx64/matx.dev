use crate::Result;
use crate::article::{self, Article};
use minijinja::{Environment, Value, context};
use std::fs;
use std::path::Path;

const TEMPLATES: [&str; 6] = [
    "layout.html",
    "index.html",
    "article.html",
    "cv.html",
    "404.html",
    "atom.xml",
];

pub fn build(dist: &Path) -> Result<()> {
    let articles = article::load_all(Path::new("articles"))?;
    let pages = render(&articles)?;

    clear(dist)?;
    copy_dir(Path::new("public"), dist)?;
    for (path, html) in pages {
        let path = dist.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, html)?;
    }
    Ok(())
}

fn render(articles: &[Article]) -> Result<Vec<(String, String)>> {
    let sources = TEMPLATES
        .iter()
        .map(|name| {
            let source = fs::read_to_string(Path::new("templates").join(name))
                .map_err(|error| format!("templates/{name}: {error}"))?;
            Ok((*name, source))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut engine = Environment::new();
    for (name, source) in &sources {
        engine.add_template(name, source)?;
    }

    let listed = articles
        .iter()
        .map(article_context)
        .collect::<Result<Vec<_>>>()?;
    let updated = articles.iter().map(Article::last_modified).max();
    let list = context! { articles => listed.clone(), updated };

    let index = engine.get_template("index.html")?.render(&list)?;
    let mut pages = vec![
        ("index.html".to_owned(), index.clone()),
        ("blog/index.html".to_owned(), index),
        (
            "atom.xml".to_owned(),
            engine.get_template("atom.xml")?.render(&list)?,
        ),
    ];
    for (template, path) in [("cv.html", "cv/index.html"), ("404.html", "404.html")] {
        let html = engine.get_template(template)?.render(context! {})?;
        pages.push((path.to_owned(), html));
    }
    for (article, context) in articles.iter().zip(&listed) {
        let html = engine
            .get_template("article.html")?
            .render(context! { article => context })?;
        pages.push((format!("blog/{}.html", article.slug), html));
    }
    Ok(pages)
}

fn article_context(article: &Article) -> Result<Value> {
    Ok(context! {
        title => &article.title,
        description => &article.description,
        date => &article.date,
        display_date => article.display_date()?,
        slug => &article.slug,
        last_modified => article.last_modified(),
        update => article.update.as_ref().map(|update| context! {
            date => &update.date,
            display_date => &update.display_date,
            id => &update.id,
        }),
        body => &article.body,
    })
}

fn clear(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from).map_err(|error| format!("{}: {error}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_urls_stay_available() {
        let dist = std::env::temp_dir().join(format!("matx-dev-{}", std::process::id()));
        build(&dist).unwrap();

        let missing: Vec<_> = [
            "index.html",
            "404.html",
            "atom.xml",
            "_headers",
            "_redirects",
            "cv/index.html",
            "blog/index.html",
            "blog/building-a-custom-static-website-generator-in-rust.html",
            "blog/choosing-depth-in-software.html",
            "blog/device-discovery-adventures.html",
            "static/files/matheus-alves-cv.pdf",
            "static/images/profile.png",
            "static/styles/main.css",
        ]
        .into_iter()
        .filter(|path| !dist.join(path).is_file())
        .collect();

        fs::remove_dir_all(&dist).unwrap();
        assert!(missing.is_empty(), "missing from the build: {missing:?}");
    }
}

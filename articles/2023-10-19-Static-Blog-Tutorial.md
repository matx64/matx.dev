---
title: "Building a Custom Static Website Generator in Rust"
description: "A step by step tutorial for turning Markdown posts into a static blog with Rust and Askama."
date: 2023-10-19
---

In this blog post, we will build a custom static website generator in Rust. It takes markdown blog posts as input and produces the HTML files for your website. The source code is split into a few modules, and we'll go through them step by step. Here's the main structure of the project:

```text
my_website/
├── src/
│   ├── lib.rs
│   ├── posts.rs
│   └── templates.rs
├── templates/
│   ├── index.html
│   └── post.html
├── blog-posts/
│   └── 2023-10-19-First-Post.md
└── static/
```

Let's start by creating the cargo project and adding the dependencies:

```sh
cargo new my_website
cargo add askama -F markdown
cargo add serde serde_yaml
```

## The /blog-posts files

The posts live in this folder. They are just regular markdown files with a YAML header on top, between two `---` lines. The header holds the post metadata and isn't rendered in the final result. Here's an example:

`2023-10-19-First-Post.md`

```yaml
---
title: "First Blog Post"
description: "An example blog post description"
date: "Oct 19, 2023"
---
~lorem ipsum~
```

## The /templates files

This folder stays at root level, where our template engine, Askama, looks for template files. Askama uses regular .html files with `{% %}` and `{{ }}` tags for the dynamic stuff. My website has only 2 templates, index and post. To keep it simple, I'll only show the important Askama parts of both.

`index.html`

```html
<div>
  <h1>Blog Posts</h1>
  <ul>
    {% for post in posts %}
    <details>
      <summary>
        <a href="blog/{{post.filename}}.html">{{post.date}} - {{post.title}}</a>
      </summary>
      <p>{{post.description}}</p>
    </details>
    {% endfor %}
  </ul>
</div>
```

`post.html`

```html
<header>
  <h1>{{ title }}</h1>
  <p>{{ date }}</p>
  <h6>{{ description }}</h6>
</header>
<hr />
<main>
  {{ body|markdown }}
</main>
```

## The src/templates.rs module

This module defines the 2 Askama template structs, `IndexTemplate` for the index page and `PostTemplate` for the blog posts.

```rust
use crate::posts::Post;
use askama::Template;

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub posts: Vec<Post>,
}

#[derive(Template)]
#[template(path = "post.html")]
pub struct PostTemplate<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub date: &'a str,
    pub body: &'a str,
}
```

## The src/posts.rs module

This module loads, parses and renders the blog posts. Let's start with the imports and a `Post` struct:

```rust
use crate::templates::PostTemplate;
use askama::Template;
use std::fs;
use std::{error::Error, path::Path};

pub struct Post {
    pub title: String,
    pub description: String,
    pub date: String,
    pub body: String,
    pub filename: String,
}
```

Now let's add 2 helper functions:

- `read_posts()` reads the contents of all files inside /blog-posts.
- `split_header_and_body()` splits the file contents into header and body.

```rust
fn read_posts() -> Result<Vec<String>, Box<dyn Error>> {
    let posts_dir = fs::read_dir("blog-posts")?;
    let mut post_contents = Vec::new();

    for file in posts_dir {
        let contents = fs::read_to_string(file?.path())?;
        post_contents.push(contents);
    }

    Ok(post_contents)
}

fn split_header_and_body(contents: String) -> (String, String) {
    let mut header = String::new();
    let mut body = String::new();
    let mut is_header = false;
    let mut finished_header = false; // prevents more than 1 headers

    for line in contents.lines() {
        if line == "---" && !finished_header {
            if is_header {
                finished_header = true;
            }
            is_header = !is_header;
        } else if is_header && !finished_header {
            header += line;
            header += "\n";
        } else {
            body += line;
            body += "\n";
        }
    }

    (header, body)
}
```

Now we add the `load_posts()` function, which uses the 2 helpers to read the files, parses each header and returns a vector of posts.

```rust
pub fn load_posts() -> Result<Vec<Post>, Box<dyn Error>> {
    let post_contents = read_posts()?;
    let mut posts = Vec::new();

    for content in post_contents {
        let (header, body) = split_header_and_body(content);
        let header: serde_yaml::Value = serde_yaml::from_str(&header)?;

        let title = header["title"].as_str().unwrap().to_string();

        let post = Post {
            title: title.clone(),
            description: header["description"].as_str().unwrap().to_string(),
            date: header["date"].as_str().unwrap().to_string(),
            body,
            filename: title.replace(" ", "-"),
        };

        posts.push(post);
    }

    Ok(posts)
}
```

The last function of this module is `render_posts()`. It renders each post with the template and writes the HTML to its own file inside `/dist/blog`.

```rust
pub fn render_posts(posts: &Vec<Post>) -> Result<(), Box<dyn Error>> {
    let target_path = Path::new("./dist/blog");
    fs::create_dir_all(target_path)?;

    for post in posts {
        let post_template = PostTemplate {
            title: &post.title,
            description: &post.description,
            date: &post.date,
            body: &post.body,
        };

        let file_path = format!("./dist/blog/{}.html", &post.filename);

        fs::write(file_path, post_template.render()?).expect("Unable to write.");
    }
    Ok(())
}
```

That's it for `posts.rs`! Only one module left.

## The src/lib.rs module

This module is the entry point of the application. I will just dump the code and explain later:

```rust
mod posts;
mod templates;

use askama::Template;
use posts::{load_posts, render_posts, Post};
use std::{error::Error, fs, io, path::Path};
use templates::IndexTemplate;

pub fn main() -> Result<(), Box<dyn Error>> {
    let target_path = Path::new("./dist");

    if target_path.is_dir() {
        fs::remove_dir_all(target_path)?;
    }

    let posts = load_posts()?;

    render_posts(&posts)?;
    render_index(posts)?;

    copy_folder(Path::new("./static"), Path::new("./dist/static"))?;

    println!("\n✅ Website successfully generated in /dist folder.");

    Ok(())
}

fn render_index(posts: Vec<Post>) -> Result<(), Box<dyn Error>> {
    let index_template = IndexTemplate { posts };

    fs::write("./dist/index.html", index_template.render()?).expect("Unable to write.");

    Ok(())
}

fn copy_folder(src: &Path, dest: &Path) -> io::Result<()> {
    if src.is_dir() {
        // Create the destination directory if it doesn't exist
        fs::create_dir_all(dest)?;

        // Iterate over the entries in the source directory
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let entry_path = entry.path();
            let new_dest = dest.join(entry.file_name());

            if entry_path.is_dir() {
                // Recursively copy subdirectories
                copy_folder(&entry_path, &new_dest)?;
            } else {
                // Copy files
                fs::copy(&entry_path, &new_dest)?;
            }
        }
    }

    Ok(())
}
```

The `main()` function deletes the old `dist` folder and loads the posts with `load_posts()`. Then it generates the HTML files with `render_posts()` and `render_index()`. At the end, `copy_folder()` recursively copies the static assets from `static/` to `dist/static/`.

## Wrapping up

The static generator + blog is now working. To build it, call `my_website::main()` from a `src/main.rs` file and run:

```sh
cargo run
```

All the files are now in the `dist` folder!

For development, you can set up a simple server and use cargo-watch to rebuild on file changes, but I'll leave that step for you to figure out. My own setup is in my [repo](https://github.com/matx64/matx.dev).

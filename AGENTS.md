# AGENTS.md

Static site generator (one Rust binary) plus the content of https://matx.dev. Output goes to `dist/`, which Cloudflare Workers serves as static assets. There is no Worker script.

## Commands

| Task | Command |
|---|---|
| Install Wrangler | `npm ci` |
| Serve with rebuild on change | `npm run dev` (port 8787, `-- --port N` to change it) |
| Generate `dist/` only | `cargo run` |
| Checks, same as CI | `cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked` |
| Check the deploy without publishing | `npm run deploy -- --dry-run` |

`npm run deploy` publishes to production. Run it only when the user asks.

Run everything from the repository root. The generator reads `articles/`, `templates/` and `public/` relative to the working directory.

## Layout

- `src/article.rs`: front matter parsing, slugs, dates, Markdown rendering (comrak).
- `src/highlight.rs`: maps syntect scopes to the four `.tok-*` CSS classes.
- `src/site.rs`: renders the templates (minijinja) and writes `dist/`. A new page needs an entry in `TEMPLATES` and in `render`.
- `templates/`: `layout.html` is the base. Pages override its `title`, `description`, `path` and `og_type` blocks, which also fill the canonical and Open Graph tags.
- `public/`: copied unchanged to the root of `dist/`. `_headers` and `_redirects` are Cloudflare configuration files.
- `wrangler.jsonc`: `build.command` runs the generator for both `dev` and `deploy`.

## Behavior to know

- The slug comes from the article title, not the file name. Changing a published title changes its URL. The `published_urls_stay_available` test lists the URLs that must exist; add new articles to it.
- Cloudflare serves `blog/x.html` at `/blog/x` and `cv/index.html` at `/cv/`. A plain static file server does not, so check URLs with `npm run dev`.
- `/` and `/blog/` have the same content. The canonical URL of both is `/`.
- The build renders every page before it clears `dist/`, so an invalid article fails the build and leaves the previous output in place. `npm run dev` prints the error and keeps serving that output. A deploy fails.
- Front matter is parsed by hand as `key: value` lines, with optional double quotes. It is not YAML.
- Raw HTML in Markdown is dropped. `:::name` blocks become `<div class="name">`.
- Files in `public/static/fonts/` are cached for a year as immutable. Rename a font file when its content changes.

## Design rules

- No JavaScript and no requests to other domains.
- One stylesheet, `public/static/styles/main.css`. Light and dark themes follow `prefers-color-scheme` through the variables in `:root`.
- One column, 720px wide at most. No cards, shadows, gradients, icons or animation. `--accent` is the only accent color.
- No page scrolls sideways at 390px. Long code lines scroll inside their own block.

## Conventions

- Keep dependencies few. Prefer the standard library for small needs.
- Avoid code comments.
- Return errors with the file they refer to instead of panicking.
- Test only contracts: article parsing and published URLs.

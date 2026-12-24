# AGENTS.md

Static site generator (one Rust binary) plus the content of https://matx.dev. Output goes to `dist/`, which Cloudflare Workers serves as static assets. There is no Worker script.

## Commands

| Task | Command |
|---|---|
| Serve with rebuild on change | `just dev` (port 8787, `just dev --port N` to change it) |
| Generate `dist/` only | `just build` |
| Checks, same as CI | `just check` (includes a deploy dry run) |

`just deploy` publishes to production. Run it only when the user asks. `just dev` and `just deploy` install Wrangler from `package-lock.json` when it is missing or outdated.

Run everything from the repository root. The generator reads `articles/`, `templates/` and `public/` relative to the working directory.

## Layout

- `src/article.rs`: front matter parsing, slugs, dates, Markdown rendering (comrak).
- `src/highlight.rs`: maps syntect scopes to the four `.tok-*` CSS classes.
- `src/site.rs`: renders the templates (minijinja) and writes `dist/`. A new page needs an entry in `TEMPLATES` and in `render`.
- `templates/`: `layout.html` is the base. Pages override its `title`, `description`, `path` and `og_type` blocks, which also fill the canonical and Open Graph tags. Articles empty the `nav` block, so their header has only the site name.
- `public/`: copied unchanged to the root of `dist/`. `_headers` and `_redirects` are Cloudflare configuration files.
- `wrangler.jsonc`: `build.command` runs the generator for both `dev` and `deploy`.

## Behavior to know

- The slug comes from the article title, not the file name. Changing a published title changes its URL. The `published_urls_stay_available` test lists the URLs that must exist; add new articles to it.
- Cloudflare serves `blog/x.html` at `/blog/x` and redirects `/cv` to the PDF through `public/_redirects`. A plain static file server does not, so check URLs with `just dev`.
- `/` and `/blog/` have the same content. The canonical URL of both is `/`.
- The build renders every page before it clears `dist/`, so an invalid article fails the build and leaves the previous output in place. `just dev` prints the error and keeps serving that output. A deploy fails.
- Front matter is parsed by hand as `key: value` lines, with optional double quotes. It is not YAML.
- Raw HTML in Markdown is dropped. `:::name` blocks become `<div class="name">`.
- `:::update YYYY-MM-DD` blocks get a date label. The latest one sets the "Updated" date next to the publication date and the `<updated>` date in the feed. Correct facts in published articles with an update block instead of rewriting the original text, unless the user asks for an inline edit.
- Files in `public/static/fonts/` are cached for a year as immutable. Rename a font file when its content changes.

## Design rules

- No JavaScript and no requests to other domains.
- One stylesheet, `public/static/styles/main.css`. Light and dark themes follow `prefers-color-scheme` through the variables in `:root`.
- One column, 680px wide at most. No cards, shadows, gradients or animation. The only icons are the header links, inline SVGs that each need an `aria-label`. They come from Bootstrap Icons, except the custom CV one. `--accent` is the only accent color.
- No page scrolls sideways at 390px. Long code lines scroll inside their own block.

## Conventions

- Keep dependencies few. Prefer the standard library for small needs.
- Avoid code comments.
- Return errors with the file they refer to instead of panicking.
- Test only contracts: article parsing, update blocks and published URLs.

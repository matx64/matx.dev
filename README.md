# matx.dev

Source of [matx.dev](https://matx.dev), my personal site and blog. A small static site generator in Rust turns the Markdown files in `articles/` into HTML, and Cloudflare Workers serves the result as static assets. The pages load no JavaScript and nothing from other domains.

## Development

You need stable [Rust](https://rustup.rs), [just](https://just.systems) and [Node.js](https://nodejs.org) 22.19 or newer. Node only runs [Wrangler](https://developers.cloudflare.com/workers/wrangler/), the Cloudflare CLI.

```sh
just dev
```

This installs Wrangler if needed, builds the site, serves it at `http://localhost:8787` and rebuilds it when an article, template, asset or source file changes. Reload the page to see the result.

Run `just` to list the other commands. `just check` runs the same checks as CI, and `just build` only generates the site into `dist/`.

## Writing an article

Add a Markdown file to `articles/`:

```md
---
title: "Device Discovery Adventures"
description: "Comparing UDP Broadcast, UDP Multicast and mDNS for device discovery."
date: 2025-09-02
---

The article starts here.
```

All three fields are required. The URL comes from the title, so this one is published at `/blog/device-discovery-adventures`. Changing the title of a published article breaks its links.

For a highlighted summary box, use:

```md
:::tldr
**TL;DR:** The summary.
:::
```

To correct or extend a published article, add an update block next to the text it refers to:

```md
:::update 2026-12-24
What changed, in Markdown.
:::
```

It renders as a box labelled "Update from Dec 24, 2026". The latest update date also shows next to the publication date and in the feed.

## Deploy

Run the `Build and Deploy` workflow manually on `main`. It needs the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` repository secrets. On pull requests and pushes to `main`, the same workflow runs the checks without deploying.

To deploy from your machine, run `just deploy`. It builds the site first.

## License

The fonts in `public/static/fonts/` are IBM Plex, under the [SIL Open Font License](public/static/fonts/LICENSE.txt). The header icons, except the CV one, are from [Bootstrap Icons](https://icons.getbootstrap.com), under the [MIT License](https://github.com/twbs/icons/blob/main/LICENSE).

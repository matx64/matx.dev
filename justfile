[private]
default:
    @just --list --unsorted

[doc("Serve the site and rebuild it on changes")]
dev *args: _install
    npx wrangler dev {{ args }}

[doc("Generate the site into dist/")]
build:
    cargo run --locked

[doc("Run the same checks as CI")]
check: _install
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    npx wrangler deploy --dry-run

[doc("Publish to production")]
deploy: _install
    npx wrangler deploy

_install:
    @[ node_modules/.package-lock.json -nt package-lock.json ] || npm ci

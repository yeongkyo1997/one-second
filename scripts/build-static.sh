#!/usr/bin/env bash
# Builds a static site for GitHub Pages into target/site:
# release build, then server-render "/" once into index.html. The page has no server functions,
# so the snapshot plus /pkg hydrates without a server.
# BASE_PATH (e.g. /one-second) must be set for both the build and the WASM to agree on asset URLs.
set -euo pipefail
cargo leptos build --release
LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=127.0.0.1:3000 ./target/release/one-second &
server=$!
trap 'kill $server' EXIT
for _ in $(seq 1 30); do
  curl -sf http://127.0.0.1:3000/ -o target/site/index.html && break
  sleep 1
done
test -s target/site/index.html

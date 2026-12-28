#!/usr/bin/env bash
# Run from the repository root on Linux x86_64. Only the scanner is pinned.
# Refresh the advisory database on every run, including scheduled reviews.
set -euo pipefail

version=0.23.0
sha256=b77993532b253fcbf550996d7716465ec3d734d4e74e7f87bfb65a19add0fb59
name="cargo-audit-x86_64-unknown-linux-gnu-v$version"
url="https://github.com/rustsec/rustsec/releases/download/cargo-audit%2Fv$version/$name.tgz"
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT

test -s Cargo.lock
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
    --retry 3 --output "$work/audit.tgz" "$url"
printf '%s  %s\n' "$sha256" "$work/audit.tgz" | sha256sum --check -
tar -xzf "$work/audit.tgz" -C "$work" "$name/cargo-audit"
"$work/$name/cargo-audit" audit --deny warnings

#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 <version> (e.g. 0.1.1)" >&2
  exit 1
fi

VERSION="${1#v}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

sed -i "0,/^version = \".*\"/s//version = \"${VERSION}\"/" Cargo.toml
if [[ -f PKGBUILD ]]; then
  sed -i "s/^pkgver=.*/pkgver=${VERSION}/" PKGBUILD
fi
if [[ -f Casks/tunekey.rb ]]; then
  sed -i "s/version \".*\"/version \"${VERSION}\"/" Casks/tunekey.rb
fi

echo "Updated version to ${VERSION} in Cargo.toml, PKGBUILD, and Casks/tunekey.rb (if present)."

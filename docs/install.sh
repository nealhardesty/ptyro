#!/bin/sh
# Bootstrap the latest ptyro release installer from GitHub Pages:
#
#   curl -fsSL https://nealhardesty.github.io/ptyro/install.sh | sh
#   curl -fsSL https://nealhardesty.github.io/ptyro/install.sh | sh -s -- --uninstall
#
# Downloads the release's install.sh to a temporary file and runs it with the same arguments
# and environment (PTYRO_VERSION, PTYRO_PREFIX, PTYRO_RELEASE_URL, PTYRO_VERIFY, ...).
set -eu

REPO=nealhardesty/ptyro
die() { printf 'install: %s\n' "$*" >&2; exit 1; }
command -v curl >/dev/null 2>&1 || die "curl is needed"

if [ -n "${PTYRO_RELEASE_URL:-}" ]; then
  url="${PTYRO_RELEASE_URL%/}/install.sh"
elif [ -n "${PTYRO_VERSION:-}" ]; then
  url="https://github.com/$REPO/releases/download/v${PTYRO_VERSION#v}/install.sh"
else
  url="https://github.com/$REPO/releases/latest/download/install.sh"
fi

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT INT TERM
curl -fsSL -o "$tmp" "$url" || die "couldn't download installer from $url"
sh "$tmp" "$@"

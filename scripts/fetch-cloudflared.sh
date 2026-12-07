#!/usr/bin/env bash
# Downloads the cloudflared binary embedded in the application (Internet
# share, v0.9.2) for one Rust target, at a pinned version, and checks its
# SHA-256 before placing it where Tauri expects an `externalBin`:
#   src-tauri/binaries/cloudflared-<target>[.exe]
# Never downloaded at run time (CLAUDE.md C2). Licence: Apache-2.0.
#
# Hashes: digests of the release assets as served by GitHub
# (https://github.com/cloudflare/cloudflared/releases/tag/2026.11.1).
# For Windows and Linux they equal the list in the release notes; the two
# macOS archives were re-uploaded after the notes were written, so the
# served digests are pinned.
set -euo pipefail

VERSION="2026.11.1"
BASE="https://github.com/cloudflare/cloudflared/releases/download/${VERSION}"
TARGET="${1:?usage: fetch-cloudflared.sh <rust-target>}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${ROOT}/src-tauri/binaries"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT"

sha() {
  if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

fetch() { # asset expected-sha256
  local file="${WORK}/$1"
  curl --fail --location --silent --show-error --retry 4 --output "$file" "${BASE}/$1"
  local got
  got="$(sha "$file")"
  if [ "$got" != "$2" ]; then
    echo "::error::cloudflared $1 : empreinte SHA-256 inattendue ($got)" >&2
    exit 1
  fi
  echo "$1 : SHA-256 vérifiée"
}

case "$TARGET" in
  x86_64-pc-windows-msvc)
    fetch cloudflared-windows-amd64.exe 341deda3db5ec498a0482254d6c38c0b7cf01a30c37bb5dd95d2216d08955e35
    cp "${WORK}/cloudflared-windows-amd64.exe" "${OUT}/cloudflared-${TARGET}.exe"
    ;;
  x86_64-unknown-linux-gnu)
    fetch cloudflared-linux-amd64 97bb3b02d23a5980fc9c15a1a270e692da1923f103f920d5b16d4931d5ab55e7
    cp "${WORK}/cloudflared-linux-amd64" "${OUT}/cloudflared-${TARGET}"
    chmod +x "${OUT}/cloudflared-${TARGET}"
    ;;
  universal-apple-darwin | aarch64-apple-darwin | x86_64-apple-darwin)
    fetch cloudflared-darwin-amd64.tgz 5e0403b188dfee71fbd9b995e7dc9910d61b661c52371935ab6475d41185632f
    fetch cloudflared-darwin-arm64.tgz 02fe4bcf08f2c09699cff30658228a739a0c47fb75f3653d1b8772a27ade4462
    mkdir -p "${WORK}/x64" "${WORK}/arm64"
    tar -xzf "${WORK}/cloudflared-darwin-amd64.tgz" -C "${WORK}/x64"
    tar -xzf "${WORK}/cloudflared-darwin-arm64.tgz" -C "${WORK}/arm64"
    X64="${WORK}/x64/cloudflared"
    ARM="${WORK}/arm64/cloudflared"
    case "$TARGET" in
      x86_64-apple-darwin) cp "$X64" "${OUT}/cloudflared-${TARGET}" ;;
      aarch64-apple-darwin) cp "$ARM" "${OUT}/cloudflared-${TARGET}" ;;
      *)
        # A universal build compiles each architecture separately first,
        # and each pass looks for its own sidecar: provide both, then the
        # universal one used by the bundle.
        cp "$X64" "${OUT}/cloudflared-x86_64-apple-darwin"
        cp "$ARM" "${OUT}/cloudflared-aarch64-apple-darwin"
        chmod +x "${OUT}/cloudflared-x86_64-apple-darwin" "${OUT}/cloudflared-aarch64-apple-darwin"
        # One binary for Apple Silicon and Intel; an archive that is
        # already universal is used as it is.
        if ! lipo -create "$X64" "$ARM" -output "${OUT}/cloudflared-${TARGET}" 2>/dev/null; then
          cp "$ARM" "${OUT}/cloudflared-${TARGET}"
        fi
        lipo -info "${OUT}/cloudflared-${TARGET}"
        ;;
    esac
    chmod +x "${OUT}/cloudflared-${TARGET}"
    ;;
  *)
    echo "::error::cible non prise en charge : $TARGET" >&2
    exit 1
    ;;
esac
ls -la "$OUT"

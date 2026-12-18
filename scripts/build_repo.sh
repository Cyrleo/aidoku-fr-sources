#!/usr/bin/env bash
set -euo pipefail

# Build, verify, and package all 9 French Aidoku sources into public/.

if [[ -d "$HOME/.cargo/bin" ]]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi
if [[ -d "$HOME/.local/bin" ]]; then
  export PATH="$HOME/.local/bin:$PATH"
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PUBLIC_DIR="$REPO_ROOT/public"
WASM_RELEASE_DIR="$REPO_ROOT/target/wasm32-unknown-unknown/release"
REPO_NAME="${AIDOKU_REPO_NAME:-Aidoku FR Sources}"

SOURCES=(
  en.atsumaru
  en.mangadex
  en.mangakatana
  en.mangaplus
  en.weebcentral
  fr.animesama
  fr.astralmanga
  fr.fmteam
  fr.lelscan
  fr.mangadex
  fr.mangaplus
  fr.mangascantrad
  fr.mangasorigines
  fr.phenixscans
  fr.scanmanga
  fr.sushiscan
  fr.toonaki
  fr.webtoon
)

REGEN_ICONS=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --regen-icons)
      REGEN_ICONS=1
      shift
      ;;
    *)
      echo "Usage: $0 [--regen-icons]" >&2
      exit 1
      ;;
  esac
done

for cmd in cargo rustup aidoku python3; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "error: required command '$cmd' not found in PATH" >&2
    exit 1
  fi
done

if ! rustup target list --installed | grep -qx 'wasm32-unknown-unknown'; then
  echo "error: rustup target 'wasm32-unknown-unknown' is not installed" >&2
  exit 1
fi

if [[ "$REGEN_ICONS" -eq 1 ]]; then
  python3 "$REPO_ROOT/scripts/generate_icons.py"
else
  missing_icons=()
  for source_id in "${SOURCES[@]}"; do
    if [[ ! -f "$REPO_ROOT/sources/$source_id/res/icon.png" ]]; then
      missing_icons+=("$source_id")
    fi
  done
  if [[ ${#missing_icons[@]} -gt 0 ]]; then
    python3 "$REPO_ROOT/scripts/generate_icons.py" "${missing_icons[@]}"
  fi
fi

STAGING_DIR="$(mktemp -d)"

cleanup() {
  rm -rf "$STAGING_DIR"
  for source_id in "${SOURCES[@]}"; do
    rm -f "$REPO_ROOT/sources/$source_id/package.aix"
  done
  if [[ -d "$WASM_RELEASE_DIR/Payload" ]]; then
    rm -rf "$WASM_RELEASE_DIR/Payload"
  fi
}
trap cleanup EXIT

for source_id in "${SOURCES[@]}"; do
  expected_wasm="${source_id//./_}.wasm"
  source_dir="$REPO_ROOT/sources/$source_id"

  # Remove stale .wasm binaries because `aidoku package` copies the first one found.
  if [[ -d "$WASM_RELEASE_DIR" ]]; then
    rm -f "$WASM_RELEASE_DIR"/*.wasm
    rm -rf "$WASM_RELEASE_DIR/Payload"
  fi
  rm -f "$source_dir/package.aix"

  echo "==> Packaging $source_id"
  (cd "$source_dir" && aidoku package)

  shopt -s nullglob
  wasm_files=("$WASM_RELEASE_DIR"/*.wasm)
  shopt -u nullglob

  if [[ ${#wasm_files[@]} -ne 1 ]] || [[ "$(basename "${wasm_files[0]}")" != "$expected_wasm" ]]; then
    echo "error: expected single wasm '$expected_wasm' for '$source_id', found: ${wasm_files[*]:-none}" >&2
    exit 1
  fi

  mv "$source_dir/package.aix" "$STAGING_DIR/${source_id}.aix"
  rm -f "$WASM_RELEASE_DIR"/*.wasm
done

echo "==> Verifying packaged .aix archives"
aidoku verify "$STAGING_DIR"/*.aix

mkdir -p "$PUBLIC_DIR/sources" "$PUBLIC_DIR/icons"
rm -f "$PUBLIC_DIR/sources/"*.aix "$PUBLIC_DIR/icons/"*.png "$PUBLIC_DIR/index.json" "$PUBLIC_DIR/index.min.json"

echo "==> Building Aidoku repository index in $PUBLIC_DIR"
aidoku build "$STAGING_DIR"/*.aix --output "$PUBLIC_DIR" --name "$REPO_NAME"

echo "==> Running deep repository verification"
python3 "$REPO_ROOT/scripts/verify_repo.py"

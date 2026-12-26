#!/usr/bin/env bash
# Build and install Notes Sheets for the current user only (no sudo, nothing outside $HOME).
#
#   scripts/install-linux.sh              build release + install
#   scripts/install-linux.sh --no-build   install an existing target/release build
#   scripts/install-linux.sh --uninstall  remove the launcher, icon and binary (keeps your sheets)
#
# Layout (XDG):
#   binary    ~/.local/bin/notes-sheets
#   launcher  ${XDG_DATA_HOME:-~/.local/share}/applications/notes-sheets.desktop
#   icon      ${XDG_DATA_HOME:-~/.local/share}/icons/hicolor/<size>/apps/notes-sheets.png
#   sheets    ${XDG_DATA_HOME:-~/.local/share}/NotesSheets/workbook.json
#   settings  ${XDG_CONFIG_HOME:-~/.config}/notes-sheets/
set -euo pipefail

APP_ID="notes-sheets"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${NOTES_SHEETS_BIN_DIR:-$HOME/.local/bin}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
APPS_DIR="$DATA_HOME/applications"
ICON_ROOT="$DATA_HOME/icons/hicolor"
SIZES=(16 32 48 64 128 256 512)

refresh_caches() {
  command -v update-desktop-database >/dev/null && update-desktop-database -q "$APPS_DIR" 2>/dev/null || true
  command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$ICON_ROOT" 2>/dev/null || true
}

uninstall() {
  rm -f "$BIN_DIR/$APP_ID" "$APPS_DIR/$APP_ID.desktop"
  for s in "${SIZES[@]}" 1024; do
    rm -f "$ICON_ROOT/${s}x${s}/apps/$APP_ID.png"
  done
  refresh_caches
  echo "Removed Notes Sheets. Your sheets and settings were left in place:"
  echo "  $DATA_HOME/NotesSheets/"
  echo "  ${XDG_CONFIG_HOME:-$HOME/.config}/notes-sheets/"
}

build=1
case "${1:-}" in
  --uninstall) uninstall; exit 0 ;;
  --no-build) build=0 ;;
  "") ;;
  -h|--help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  *) echo "Unknown option: $1" >&2; exit 2 ;;
esac

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "This installer is for Linux." >&2
  exit 1
fi

if (( build )); then
  command -v cargo >/dev/null || { echo "cargo not found (install Rust: omarchy pkg add rustup)" >&2; exit 1; }
  features=()
  # The ODBC connector links libodbc (unixODBC). Build without it when it isn't installed,
  # so no system package is required; every other connector still works.
  if ! { ldconfig -p 2>/dev/null | grep -q 'libodbc\.so'; } && [[ ! -e /usr/lib/libodbc.so ]]; then
    echo "unixODBC not found: building without the ODBC connector (omarchy pkg add unixodbc to enable it)."
    features=(--no-default-features)
  fi
  (cd "$ROOT" && cargo build --release --locked "${features[@]}")
fi

SRC_BIN="${CARGO_TARGET_DIR:-$ROOT/target}/release/$APP_ID"
[[ -x "$SRC_BIN" ]] || { echo "No release build at $SRC_BIN" >&2; exit 1; }

install -Dm755 "$SRC_BIN" "$BIN_DIR/$APP_ID"

# Icons: resize the 1024px master when ImageMagick is available (it is on Omarchy).
SRC_ICON="$ROOT/assets/icon_1024.png"
resize=""
if command -v magick >/dev/null; then resize="magick"; elif command -v convert >/dev/null; then resize="convert"; fi
for s in "${SIZES[@]}"; do
  dest="$ICON_ROOT/${s}x${s}/apps/$APP_ID.png"
  mkdir -p "$(dirname "$dest")"
  if [[ -n "$resize" ]]; then
    "$resize" "$SRC_ICON" -resize "${s}x${s}" "$dest"
  fi
done
[[ -n "$resize" ]] || install -Dm644 "$SRC_ICON" "$ICON_ROOT/1024x1024/apps/$APP_ID.png"

# Launcher entry with the absolute binary path (works even if ~/.local/bin isn't on PATH yet).
mkdir -p "$APPS_DIR"
sed "s|@BIN@|$BIN_DIR/$APP_ID|g" "$ROOT/packaging/linux/$APP_ID.desktop" > "$APPS_DIR/$APP_ID.desktop"
chmod 644 "$APPS_DIR/$APP_ID.desktop"

refresh_caches

echo "Installed Notes Sheets"
echo "  binary   $BIN_DIR/$APP_ID"
echo "  launcher $APPS_DIR/$APP_ID.desktop"
case ":$PATH:" in *":$BIN_DIR:"*) ;; *) echo "  note: $BIN_DIR is not on PATH; the launcher still works." ;; esac
if [[ -f "${XDG_STATE_HOME:-$HOME/.local/state}/omarchy/current/theme/colors.toml" ]]; then
  echo "  Omarchy detected: the 'Omarchy' theme skin follows 'omarchy theme set' live."
fi

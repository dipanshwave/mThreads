#!/bin/sh
# Install mThreads for the current user (no root needed).
#   ./install.sh            install
#   ./install.sh --uninstall
set -eu
BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
here="$(cd "$(dirname "$0")" && pwd)"

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$BIN/mthreads" "$DATA/applications/mthreads.desktop" "$DATA/mime/packages/mthreads.xml"
    command -v update-mime-database >/dev/null && update-mime-database "$DATA/mime" || true
    command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" || true
    echo "mThreads removed (settings kept in ~/.config/mthreads)."
    exit 0
fi

mkdir -p "$BIN" "$DATA/applications" "$DATA/mime/packages"
install -m 755 "$here/mthreads" "$BIN/mthreads"
install -m 644 "$here/mthreads.desktop" "$DATA/applications/mthreads.desktop"
cat > "$DATA/mime/packages/mthreads.xml" <<'XML'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-mthreads">
    <comment>mThreads graph</comment>
    <glob pattern="*.mthx"/>
    <glob pattern="*.madhu"/>
  </mime-type>
</mime-info>
XML
command -v update-mime-database >/dev/null && update-mime-database "$DATA/mime" || true
command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" || true
command -v xdg-mime >/dev/null && xdg-mime default mthreads.desktop application/x-mthreads || true

echo "Installed to $BIN/mthreads"
case ":$PATH:" in *":$BIN:"*) ;; *) echo "Note: add $BIN to your PATH to run 'mthreads' from a terminal." ;; esac

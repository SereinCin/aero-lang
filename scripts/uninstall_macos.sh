#!/usr/bin/env sh
# Aero — macOS uninstaller
# Thin wrapper around the installer's --uninstall flag.
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
exec "${HERE}/install_macos.sh" --uninstall "$@"

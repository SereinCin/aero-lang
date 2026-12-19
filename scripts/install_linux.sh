#!/usr/bin/env sh
# Aero — Linux installer
#
# Installs the aero compiler to ~/.aero, adds it to PATH, and creates an
# "Aero Terminal" launcher so you can open a dedicated shell pre-loaded
# with the Aero environment (the Linux analogue of the Windows Start-menu
# shortcut).
#
# Usage:
#   ./install_linux.sh                       install for the current user (~/.aero)
#   ./install_linux.sh --prefix /custom/path  install somewhere else
#   ./install_linux.sh --binary path/to/aero  install a locally built binary
#   ./install_linux.sh --uninstall            remove the install
#
# Where the binary comes from, in order:
#   1. --binary <path> (target/release/aero after a source build)
#   2. bin/aero next to this script (that is how the release tarball ships it)
#   3. ../target/release/aero (this script run straight from the source tree)
#
# Dependencies:
#   - Linux x86_64 or aarch64 with glibc. The release build is native, not
#     static, so an older glibc than the release host will not run it.
#   - gcc + binutils (ld, ar) at compile time. `aero run` and `aero build`
#     both finish by driving gcc, so without it the compiler installs fine
#     and then fails with "cannot start linker". Install build-essential on
#     Debian/Ubuntu, base-devel on Arch, gcc + binutils on Fedora.
#   - LLVM is not needed: the aero binary carries LLVM 22 inside it.
#   Run scripts/smoke_linux.sh afterwards to prove the three basic commands
#   work on a clean machine.
#
# The script is idempotent: re-running it just refreshes the files.

set -e

PREFIX="${HOME}/.aero"
BINARY=""
UNINSTALL=0

while [ $# -gt 0 ]; do
    case "$1" in
        --uninstall) UNINSTALL=1 ;;
        --prefix=*) PREFIX="${1#--prefix=}" ;;
        --prefix)
            shift
            [ $# -gt 0 ] || { echo "--prefix 后面要跟路径" >&2; exit 2; }
            PREFIX="$1"
            ;;
        --binary=*) BINARY="${1#--binary=}" ;;
        --binary)
            shift
            [ $# -gt 0 ] || { echo "--binary 后面要跟 aero 二进制路径" >&2; exit 2; }
            BINARY="$1"
            ;;
        -h | --help)
            sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "不认识的参数：$1（试试 --help）" >&2
            exit 2
            ;;
    esac
    shift
done

if [ "$UNINSTALL" = "1" ]; then
    echo "Removing ${PREFIX} ..."
    rm -rf "${PREFIX}"
    # strip the PATH lines we added from every shell rc we know about
    for rc in "${HOME}/.bashrc" "${HOME}/.zshrc" "${HOME}/.profile"; do
        [ -f "$rc" ] && sed -i '\|Aero environment|d; \|aero/bin|d' "$rc" 2>/dev/null || true
    done
    echo "Done. Close your terminals and reopen them."
    exit 0
fi

HERE="$(cd "$(dirname "$0")" && pwd)"

# 没给 --binary 就按顺序找：release 包里的 bin/aero，或者源码树里的构建产物。
if [ -z "$BINARY" ]; then
    if [ -f "${HERE}/bin/aero" ]; then
        BINARY="${HERE}/bin/aero"
    elif [ -f "${HERE}/../target/release/aero" ]; then
        BINARY="${HERE}/../target/release/aero"
    else
        echo "找不到 aero 二进制。" >&2
        echo "在源码树里先编译：  cargo build --release" >&2
        echo "或者指定路径：      $0 --binary path/to/aero" >&2
        exit 1
    fi
fi

if [ ! -f "$BINARY" ]; then
    echo "$BINARY 不存在" >&2
    exit 1
fi

mkdir -p "${PREFIX}/bin"
cp "$BINARY" "${PREFIX}/bin/aero"
chmod +x "${PREFIX}/bin/aero"

# 版本号以装进去的二进制为准，脚本里不再写死。
VERSION="$("${PREFIX}/bin/aero" --version 2>/dev/null | awk '{ print $2 }')"
if [ -z "$VERSION" ]; then
    echo "${BINARY} 跑不起来（--version 没有输出），换一个再看。" >&2
    exit 1
fi
echo "Installing Aero ${VERSION} to ${PREFIX} ..."

# Optional core crates (pure Aero libs) — copied for offline use.
if [ -d "${HERE}/plugins" ]; then
    cp -r "${HERE}/plugins" "${PREFIX}/plugins"
fi

# Aero Terminal launcher: opens a fresh shell with Aero in PATH.
cat > "${PREFIX}/bin/aero-term" <<'EOF'
#!/usr/bin/env sh
# Aero Terminal — dedicated shell with the Aero environment loaded.
export AERO_HOME="$HOME/.aero"
export PATH="$AERO_HOME/bin:$PATH"
echo
echo "  Aero $("$AERO_HOME/bin/aero" --version 2>/dev/null | cut -d' ' -f2) — Aero Programming Language"
echo "  Type \"aero --help\" for usage."
echo
cd "$HOME"
exec "$SHELL"
EOF
chmod +x "${PREFIX}/bin/aero-term"

# Idempotently add ${PREFIX}/bin to PATH in the user's shell rc files.
PATH_LINE="export PATH=\"${PREFIX}/bin:\$PATH\"   # Aero environment"
# 全新的账户可能一个 rc 文件都没有，先补 ~/.profile，否则 PATH 没地方写。
if [ ! -f "${HOME}/.bashrc" ] && [ ! -f "${HOME}/.zshrc" ] && [ ! -f "${HOME}/.profile" ]; then
    : > "${HOME}/.profile"
    echo "  Created ${HOME}/.profile"
fi
for rc in "${HOME}/.bashrc" "${HOME}/.zshrc" "${HOME}/.profile"; do
    if [ -f "$rc" ] && ! grep -qF "# Aero environment" "$rc" 2>/dev/null; then
        printf '\n# Aero environment\n%s\n' "$PATH_LINE" >> "$rc"
        echo "  Added PATH entry to $rc"
    fi
    
done

# Create a desktop launcher so Aero Terminal shows up in the app menu.
if command -v desktop-file-install >/dev/null 2>&1; then
    mkdir -p "${HOME}/.local/share/applications"
    cat > "${HOME}/.local/share/applications/aero-term.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Aero Terminal
Comment=Aero Programming Language terminal
Exec=${PREFIX}/bin/aero-term
Terminal=true
Categories=Development;
EOF
    echo "  Desktop launcher created."
fi

echo
echo "Install complete."
echo "  - Open \"Aero Terminal\" from your app menu, or run:  ${PREFIX}/bin/aero-term"
echo "  - New terminals will have 'aero' on PATH automatically."

# aero run/build 最后都靠 gcc 链接，没有的话现在说一声，省得半小时后才发现。
if ! command -v gcc >/dev/null 2>&1 && ! command -v cc >/dev/null 2>&1; then
    echo
    echo "注意：没找到 gcc，aero run / aero build 会报 \"cannot start linker\"。" >&2
    echo "      Debian/Ubuntu: sudo apt install build-essential" >&2
    echo "      Fedora: sudo dnf install gcc binutils   Arch: sudo pacman -S base-devel" >&2
fi

echo
echo "跑 scripts/smoke_linux.sh 可以确认 aero --version / run / build 都通。"
echo

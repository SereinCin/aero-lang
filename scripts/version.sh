#!/usr/bin/env sh
# Aero 版本号工具。
#
# 版本的唯一来源是根目录 Cargo.toml 里的 [workspace.package] version，
# `aero --version` 直接读它（env!("CARGO_PKG_VERSION")），不用管。
# 剩下那些改不了的花名册 —— Dockerfile 的 ARG、Windows 安装脚本的标题、
# README 里的 release 下载地址、release 工作流的默认 tag —— 都由这个脚本
# 生成，别手改。
#
# 用法：
#   scripts/version.sh                  打印版本号，例如 1.2.6
#   scripts/version.sh --tag            打印 tag，例如 v1.2.6
#   scripts/version.sh --check          检查派生文件有没有跟 Cargo.toml 跑偏
#   scripts/version.sh --check --aero target/release/aero
#                                       连编译出来的二进制一起核对
#   scripts/version.sh --sync           把版本号写回派生文件
#
# --check 通过时退出码 0，有漂移时退出码 1 并列出具体行。

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"

# 只认顶层那个 version = "x.y.z"，crate 里的都是 version.workspace = true。
VERSION=$(awk -F'"' '/^version = "/ { print $2; exit }' Cargo.toml)
VER_RE='[0-9]+\.[0-9]+\.[0-9]+'
case "$VERSION" in
    "" | *[!0-9.]* | *..* | .* | *. | *.*.*.*)
        echo "从 Cargo.toml 读到的版本号不对劲：'$VERSION'" >&2
        exit 1
        ;;
esac

# 派生文件清单。改这里之前先想清楚：能不能干脆不写版本号。
FILES="
Dockerfile
.github/workflows/release.yml
README.md
README.zh-CN.md
installer/Aero.iss
installer/files/aero_cmd.bat
installer/files/aero_env.bat
installer/files/install.bat
installer/files/uninstall.bat
installer/files/update.bat
"

# render <文件>：把文件里的旧版本号换成 $VERSION，结果打到 stdout。
# 每条 sed 表达式都写成「锚定在某句话上」，避免误伤正文里提到的历史版本。
render() {
    case "$1" in
    Dockerfile)
        sed -E \
            -e "s#(docker build -t aero-lang/aero:)v?$VER_RE#\1v$VERSION#" \
            -e "s#^(ARG AERO_VERSION=)v?$VER_RE\$#\1v$VERSION#" \
            "$1"
        ;;
    .github/workflows/release.yml)
        sed -E \
            -e "s#^( *default: \")v?$VER_RE(\"\$)#\1v$VERSION\2#" \
            "$1"
        ;;
    README.md | README.zh-CN.md)
        sed -E \
            -e "s#(Current release: \*\*)$VER_RE(\*\*)#\1$VERSION\2#" \
            -e "s#(aero-)v?$VER_RE(-[a-z0-9_]+)#\1v$VERSION\2#" \
            -e "s#(releases/download/)v?$VER_RE(/)#\1v$VERSION\2#" \
            "$1"
        ;;
    installer/Aero.iss)
        # InnoSetup 脚本：注释行 + #define MyAppVersion（用 | 当分隔符，
        # 因为 `#define` 里自带 #）
        sed -E \
            -e "s|^(; Aero )v?$VER_RE( — Windows Installer)|\1$VERSION\2|" \
            -e "s|^(#define MyAppVersion \")v?$VER_RE(\")|\1$VERSION\2|" \
            "$1"
        ;;
    installer/files/*.bat)
        # 批处理里的 title 行、echo 横幅、update.bat 的当前版本和下载文件名
        sed -E \
            -e "s#^(title Aero )v?$VER_RE#\1$VERSION#" \
            -e "s#^(echo +Aero )v?$VER_RE#\1$VERSION#" \
            -e "s#^(echo +Current version: )v?$VER_RE#\1v$VERSION#" \
            -e "s#(aero-)v?$VER_RE(-windows-x86_64)#\1v$VERSION\2#" \
            "$1"
        ;;
    *)
        cat "$1"
        ;;
    esac
}

# 结构检查：workspace 里每个 crate 都必须吃 workspace 的版本，不能自己写死。
check_single_source() {
    bad=0
    for manifest in crates/*/Cargo.toml; do
        if ! grep -q '^version\.workspace = true$' "$manifest"; then
            echo "  $manifest 没有用 version.workspace = true" >&2
            bad=1
        fi
    done
    # 安装脚本里不该再出现写死的版本号，装完直接问二进制。
    if grep -Eqi 'aero [0-9]+\.[0-9]+\.[0-9]+' scripts/install_*.sh scripts/uninstall_*.sh 2>/dev/null; then
        echo "  scripts/install_*.sh 里还有写死的版本号" >&2
        bad=1
    fi
    # Dockerfile 的 LABEL 必须跟着 ARG 走，不能自己写一个。
    if ! grep -q '^LABEL version="\$AERO_VERSION"$' Dockerfile; then
        echo "  Dockerfile 的 LABEL version 没有引用 \$AERO_VERSION" >&2
        bad=1
    fi
    return $bad
}

# Cargo.lock 里 workspace 成员的版本也应该是同一个数。
check_lock() {
    bad=0
    for pkg in aero-cli aero-ir aero-hir aero-lex aero-parse aero-pm aero-std aero-fmt aero-clippy; do
        locked=$(awk -v name="$pkg" '
            /^name = / { cur = $3 }
            /^version = / && cur == "\"" name "\"" { gsub(/"/, "", $3); print $3; exit }
        ' Cargo.lock)
        if [ -n "$locked" ] && [ "$locked" != "$VERSION" ]; then
            echo "  Cargo.lock 里 $pkg 是 $locked，Cargo.toml 是 $VERSION" >&2
            bad=1
        fi
    done
    return $bad
}

do_check() {
    status=0
    echo "Cargo.toml 版本：$VERSION"
    for f in $FILES; do
        if [ ! -f "$f" ]; then
            echo "  缺文件：$f" >&2
            status=1
            continue
        fi
        tmp=$(mktemp)
        render "$f" >"$tmp"
        if cmp -s "$f" "$tmp"; then
            echo "  ok   $f"
        else
            echo "  漂移 $f：" >&2
            diff -u "$f" "$tmp" | sed -n '3,40p' | sed 's/^/    /' >&2
            status=1
        fi
        rm -f "$tmp"
    done
    check_single_source || status=1
    check_lock || status=1

    if [ -n "${AERO_BIN:-}" ]; then
        got=$("$AERO_BIN" --version 2>/dev/null | awk '{ print $2 }')
        if [ "$got" = "$VERSION" ]; then
            echo "  ok   $AERO_BIN --version = $got"
        else
            echo "  $AERO_BIN --version 报的是 '$got'，Cargo.toml 是 $VERSION" >&2
            status=1
        fi
    fi

    if [ "$status" -eq 0 ]; then
        echo "版本一致。"
    else
        echo "版本号漂了，跑 scripts/version.sh --sync 同步，或者把 Cargo.toml 改回去。" >&2
    fi
    return $status
}

do_sync() {
    changed=0
    for f in $FILES; do
        [ -f "$f" ] || continue
        tmp=$(mktemp)
        render "$f" >"$tmp"
        if cmp -s "$f" "$tmp"; then
            rm -f "$tmp"
        else
            cat "$tmp" >"$f"
            rm -f "$tmp"
            echo "更新 $f"
            changed=$((changed + 1))
        fi
    done
    if [ "$changed" -eq 0 ]; then
        echo "所有派生文件已经是 $VERSION。"
    else
        echo "同步完成，改了 $changed 个文件。"
    fi
}

MODE=print
AERO_BIN=""
while [ $# -gt 0 ]; do
    case "$1" in
    --check) MODE=check ;;
    --sync) MODE=sync ;;
    --tag) MODE=tag ;;
    --aero)
        shift
        AERO_BIN=${1:-}
        [ -n "$AERO_BIN" ] || { echo "--aero 后面要跟二进制路径" >&2; exit 2; }
        ;;
    -h | --help)
        sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
        exit 0
        ;;
    *)
        echo "不认识的参数：$1" >&2
        exit 2
        ;;
    esac
    shift
done

case "$MODE" in
print) echo "$VERSION" ;;
tag) echo "v$VERSION" ;;
check) do_check ;;
sync) do_sync ;;
esac

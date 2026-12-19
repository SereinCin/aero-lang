#!/usr/bin/env sh
# Aero Linux 开箱自检 —— 装完之后那三条命令到底通不通。
#
# 用法（在仓库根目录跑）：
#   scripts/smoke_linux.sh                              用 PATH 里的 aero
#   scripts/smoke_linux.sh --aero target/release/aero   用指定的二进制
#   scripts/smoke_linux.sh --from target/release/aero   先跑 install_linux.sh 装到临时目录，再测
#   scripts/smoke_linux.sh --package aero-v1.2.6-linux-x86_64.tar.gz
#                                                       从 release 产物里的 install_linux.sh 安装，再测
#
# 检查的三条：
#   1. aero --version
#   2. aero run examples/hello.aero
#   3. aero build examples/hello.aero，再把产出的可执行文件跑一遍
#
# 依赖：
#   - Linux x86_64 或 aarch64 + glibc（release 二进制是 native build）
#   - gcc 和 binutils：aero run / build 最后都调用 gcc 链接。缺了会报
#     "cannot start linker"，脚本会在结尾提醒。Debian/Ubuntu 装 build-essential。
#   - 不需要 LLVM，aero 二进制里自带 LLVM 22
# 全程在 mktemp 出来的目录里跑，跑完删掉，不碰仓库也不碰真实的 $HOME。

set -u

ROOT=$(cd "$(dirname "$0")/.." && pwd)
HELLO_SRC="${ROOT}/examples/hello.aero"

MODE=use
AERO=""
FROM=""
PKG=""

while [ $# -gt 0 ]; do
    case "$1" in
        --aero=*) AERO="${1#--aero=}" ;;
        --aero)
            shift
            [ $# -gt 0 ] || { echo "--aero 后面要跟路径" >&2; exit 2; }
            AERO="$1"
            ;;
        --from=*) FROM="${1#--from=}"; MODE=install ;;
        --from)
            shift
            [ $# -gt 0 ] || { echo "--from 后面要跟路径" >&2; exit 2; }
            FROM="$1"
            MODE=install
            ;;
        --package=*) PKG="${1#--package=}"; MODE=package ;;
        --package)
            shift
            [ $# -gt 0 ] || { echo "--package 后面要跟 tar.gz 路径" >&2; exit 2; }
            PKG="$1"
            MODE=package
            ;;
        -h | --help)
            sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "不认识的参数：$1（试试 --help）" >&2
            exit 2
            ;;
    esac
    shift
done

[ -f "$HELLO_SRC" ] || {
    echo "找不到 $HELLO_SRC，请在 aero-lang 仓库里跑这个脚本。" >&2
    exit 2
}

SANDBOX=$(mktemp -d)
trap 'rm -rf "$SANDBOX"' EXIT
HOME_DIR="${SANDBOX}/home"
PREFIX="${SANDBOX}/prefix"
WORK="${SANDBOX}/work"
mkdir -p "$HOME_DIR" "$WORK"

pass=0
fail=0
ok() { echo "  PASS  $1"; pass=$((pass + 1)); }
no() { echo "  FAIL  $1"; fail=$((fail + 1)); }

echo "== 环境 =="
echo "  $(uname -s) $(uname -m)"
if command -v gcc >/dev/null 2>&1; then
    echo "  gcc: $(gcc --version 2>/dev/null | head -n 1)"
elif command -v cc >/dev/null 2>&1; then
    echo "  cc: $(cc --version 2>/dev/null | head -n 1)"
else
    echo "  gcc: 没找到，aero run / build 会链接失败"
fi
[ -n "${AERO_LINKER:-}" ] && echo "  AERO_LINKER=$AERO_LINKER"

case "$MODE" in
use)
    if [ -z "$AERO" ]; then
        AERO=$(command -v aero 2>/dev/null || true)
    fi
    if [ -z "$AERO" ]; then
        echo "PATH 里没有 aero，用 --aero <path> 指定一个。" >&2
        exit 2
    fi
    echo "== 用现成的 $AERO =="
    ;;
install)
    [ -x "$FROM" ] || { echo "$FROM 不是可执行文件。" >&2; exit 2; }
    echo "== install_linux.sh 装本地构建产物 =="
    if ! HOME="$HOME_DIR" sh "${ROOT}/scripts/install_linux.sh" --prefix "$PREFIX" --binary "$FROM"; then
        echo "安装脚本失败。" >&2
        exit 1
    fi
    AERO="${PREFIX}/bin/aero"
    ;;
package)
    [ -f "$PKG" ] || { echo "$PKG 不存在。" >&2; exit 2; }
    echo "== 解包 release 产物，用包里的 install_linux.sh 装 =="
    mkdir -p "${SANDBOX}/pkg"
    if ! tar -xzf "$PKG" -C "${SANDBOX}/pkg"; then
        echo "解包 $PKG 失败。" >&2
        exit 1
    fi
    if ! HOME="$HOME_DIR" sh "${SANDBOX}/pkg/install_linux.sh" --prefix "$PREFIX"; then
        echo "包里的安装脚本失败（发行包里有 bin/aero 吗？）。" >&2
        exit 1
    fi
    AERO="${PREFIX}/bin/aero"
    ;;
esac

cp "$HELLO_SRC" "${WORK}/hello.aero"

echo "== 1/3 aero --version =="
if ver_out=$("$AERO" --version 2>&1); then
    echo "  $ver_out"
    case "$ver_out" in
    "aero "[0-9]*.[0-9]*.[0-9]*)
        want=$(sh "${ROOT}/scripts/version.sh" 2>/dev/null || true)
        if [ -n "$want" ] && [ "$ver_out" != "aero $want" ]; then
            no "版本对不上：装的是 '$ver_out'，仓库 Cargo.toml 是 $want"
        else
            ok "aero --version 正常"
        fi
        ;;
    *) no "aero --version 输出不像版本号：$ver_out" ;;
    esac
else
    no "aero --version 退出码非 0：$ver_out"
fi

echo "== 2/3 aero run hello.aero =="
if run_out=$(cd "$WORK" && "$AERO" run hello.aero 2>&1); then
    if printf '%s\n' "$run_out" | grep -q "Aero is alive!"; then
        ok "aero run 跑起来了"
    else
        no "aero run 退出码 0 但没有预期的输出"
        printf '%s\n' "$run_out" | sed 's/^/    /'
    fi
else
    no "aero run 退出码非 0"
    printf '%s\n' "$run_out" | sed 's/^/    /'
fi

echo "== 3/3 aero build hello.aero =="
if build_out=$(cd "$WORK" && "$AERO" build hello.aero 2>&1); then
    exe_path=$(printf '%s\n' "$build_out" | tail -n 1)
    case "$exe_path" in
    /*) ;;
    *) exe_path="${WORK}/${exe_path}" ;;
    esac
    if [ -x "$exe_path" ]; then
        if exe_out=$("$exe_path" 2>&1) && printf '%s\n' "$exe_out" | grep -q "Aero is alive!"; then
            ok "aero build 产出的 $(basename "$exe_path") 能直接跑"
        else
            no "aero build 产出 $exe_path，但跑起来不对"
            printf '%s\n' "$exe_out" | sed 's/^/    /'
        fi
    else
        no "aero build 说产出了 $exe_path，可是文件不在"
        printf '%s\n' "$build_out" | sed 's/^/    /'
    fi
else
    no "aero build 退出码非 0"
    printf '%s\n' "$build_out" | sed 's/^/    /'
fi

echo
echo "== 结果：$pass 通 / $fail 挂 =="
if [ "$fail" -gt 0 ]; then
    if ! command -v gcc >/dev/null 2>&1 && ! command -v cc >/dev/null 2>&1; then
        echo "先装 gcc 再来：Debian/Ubuntu 用 sudo apt install build-essential。" >&2
        echo "aero 编译完最后一步是调 gcc 链接，没有 gcc 这三条命令跑不通。" >&2
    fi
    exit 1
fi
exit 0

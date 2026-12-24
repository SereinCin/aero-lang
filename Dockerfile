# ============================================================
#  Aero Programming Language — Docker official image
#  Build:   docker build -t aero-lang/aero:v1.2.7 .
#  Run:     docker run --rm -v $(pwd):/workspace aero-lang/aero run hello.aero
#  Shell:   docker run --rm -it aero-lang/aero
# ============================================================

# 版本号唯一来源是根目录 Cargo.toml 的 [workspace.package] version。
# 下面这个默认值由 scripts/version.sh --sync 生成，scripts/version.sh --check
# 会盯着它；CI 构建时用 build-arg AERO_VERSION=github.ref_name 覆盖。
# 放在第一个 FROM 之前声明，后面每个 stage 再 ARG 一次就能沿用默认值，
# 这样下载地址、LABEL 和镜像 tag 用的是同一个数。
ARG AERO_VERSION=v1.2.7

FROM ubuntu:22.04 AS builder

ARG AERO_VERSION

# Non-interactive apt
ENV DEBIAN_FRONTEND=noninteractive

# Install build dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    xz-utils \
    && rm -rf /var/lib/apt/lists/*

# Download and install Aero
# Note: only the linux-x86_64 asset is currently published by CI.
# AERO_VERSION is the FULL tag including the leading "v" (e.g. v1.2.6) to match
# github.ref_name passed by CI (docker/build-push-action build-args), so the
# asset name and download URL are built with a single "v".
RUN BINARY="aero-${AERO_VERSION}-linux-x86_64.tar.gz"; \
    curl -fsSL "https://github.com/SereinCin/aero-lang/releases/download/${AERO_VERSION}/${BINARY}" \
         -o /tmp/aero.tar.gz && \
    tar -xzf /tmp/aero.tar.gz -C /tmp && \
    cp /tmp/bin/aero /usr/local/bin/aero && \
    rm -rf /tmp/aero.tar.gz /tmp/bin

# ── Runtime stage ───────────────────────────────────────────
# CI builds on ubuntu-latest (24.04 / glibc 2.39), so run on 24.04 to avoid
# GLIBC version mismatches with the compiled binary.
FROM ubuntu:24.04

ARG AERO_VERSION

LABEL maintainer="Aero Team"
LABEL description="Aero Programming Language — Linux Docker Image"
# 跟着 ARG 走，不再单独写一个版本号（以前这里停在 1.2.0 就是漂了）。
LABEL version="$AERO_VERSION"

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/local/bin/aero /usr/local/bin/aero

# Verify the install, and that the downloaded binary really is ${AERO_VERSION}.
# 拉错资产、tag 和二进制对不上时，镜像直接构建失败，比事后发现好。
RUN aero --help >/dev/null 2>&1 \
    && test "$(aero --version)" = "aero ${AERO_VERSION#v}" \
    || { echo "aero --version 不是 ${AERO_VERSION#v}"; exit 1; }

WORKDIR /workspace

# Default command: show help
CMD ["aero", "--help"]

# Usage examples:
#   docker run --rm -v $(pwd):/workspace aero-lang/aero run hello.aero
#   docker run --rm -it aero-lang/aero
#   docker run --rm -v $(pwd):/workspace aero-lang/aero build hello.aero

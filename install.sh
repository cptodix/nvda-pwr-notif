#!/bin/sh
# Online installer for nvda-pwr-notif
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/cptodix/nvda-pwr-notif/main/install.sh | sh
#
# Installs the binary to $BIN_DIR (default: ~/.local/bin), writes a systemd
# user service unit, and enables it. Falls back to building from source when
# no prebuilt release matches this machine.

set -eu

REPO="cptodix/nvda-pwr-notif"
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
UNIT_DIR="${UNIT_DIR:-$HOME/.config/systemd/user}"
SERVICE_NAME="nvda-pwr-notif.service"

die() {
    echo "install: $*" >&2
    exit 1
}

[ "$(uname -s)" = "Linux" ] || die "this installer supports Linux only"

case "$(uname -m)" in
    x86_64) ARCH="x86_64" ;;
    aarch64 | arm64) ARCH="aarch64" ;;
    *) die "unsupported architecture: $(uname -m)" ;;
esac

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

install_from_release() {
    command -v curl >/dev/null 2>&1 || return 1
    local api="https://api.github.com/repos/$REPO/releases/latest"
    local json tag url

    json="$(curl -fsSL "$api" 2>/dev/null)" || return 1
    tag="$(printf '%s' "$json" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
    [ -n "$tag" ] || return 1
    url="$(printf '%s' "$json" | tr ',' '\n' \
        | sed -n 's/.*"browser_download_url": *"\([^"]*\)".*/\1/p' \
        | grep "nvda-pwr-notif-linux-$ARCH" | head -n1)"
    [ -n "$url" ] || return 1

    echo "install: downloading $tag (linux-$ARCH)"
    curl -fsSL "$url" -o "$TMPDIR/release.tar.gz" || return 1
    tar -xzf "$TMPDIR/release.tar.gz" -C "$TMPDIR" || return 1
    [ -f "$TMPDIR/nvda-pwr-notif" ] || return 1
    install -Dm755 "$TMPDIR/nvda-pwr-notif" "$BIN_DIR/nvda-pwr-notif" || return 1
}

build_from_source() {
    command -v cargo >/dev/null 2>&1 || die "no prebuilt release for this machine and cargo is not installed; install Rust via https://rustup.rs"
    command -v git >/dev/null 2>&1 || die "git is required to build from source"
    echo "install: no prebuilt release found, building from source (this may take a few minutes)"
    git clone --depth 1 "https://github.com/$REPO.git" "$TMPDIR/src" || die "clone failed"
    (cd "$TMPDIR/src" && cargo build --release) || die "cargo build failed"
    install -Dm755 "$TMPDIR/src/target/release/nvda-pwr-notif" "$BIN_DIR/nvda-pwr-notif"
}

if ! install_from_release; then
    build_from_source
fi

echo "install: binary at $BIN_DIR/nvda-pwr-notif"

if command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload 2>/dev/null; then
    mkdir -p "$UNIT_DIR"
    cat >"$UNIT_DIR/$SERVICE_NAME" <<EOF
[Unit]
Description=Systray monitor for NVIDIA laptop GPU power limit
Documentation=https://github.com/$REPO

[Service]
Type=simple
ExecStart=$BIN_DIR/nvda-pwr-notif
Restart=on-failure
RestartSec=5
Nice=10
MemoryMax=100M

[Install]
WantedBy=default.target
EOF
    systemctl --user enable "$SERVICE_NAME" >/dev/null 2>&1 || \
        echo "install: warning: could not enable the service; enable it manually"
    systemctl --user restart "$SERVICE_NAME" 2>/dev/null || \
        echo "install: warning: service did not start; check: journalctl --user -u $SERVICE_NAME"
    echo "install: systemd user service installed and started"
else
    echo "install: systemd user session not available"
    echo "install: start manually or enable later with:"
    echo "  systemctl --user daemon-reload && systemctl --user enable --now $SERVICE_NAME"
fi

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "install: note: $BIN_DIR is not in your PATH" ;;
esac

echo "install: done"
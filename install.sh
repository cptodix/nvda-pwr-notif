#!/bin/sh
# Online installer for nvda-pwr-notif
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/cptodix/nvda-pwr-notif/main/install.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/cptodix/nvda-pwr-notif/main/install.sh | sh -s -- uninstall
#
# Installs the latest prebuilt release (falls back to a source build), writes a
# systemd user service unit and (re)starts it. Re-running the script updates an
# existing install in place. `uninstall` removes the service, binary and config.

set -eu

REPO="cptodix/nvda-pwr-notif"
GIT_URL="${GIT_URL:-https://github.com/$REPO.git}"
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
UNIT_DIR="${UNIT_DIR:-$HOME/.config/systemd/user}"
CONFIG_DIR="${CONFIG_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/nvda-pwr-notif}"
SERVICE_NAME="nvda-pwr-notif.service"

die() {
    echo "install: $*" >&2
    exit 1
}

systemd_available() {
    command -v systemctl >/dev/null 2>&1
}

stop_service() {
    if systemd_available; then
        systemctl --user stop "$SERVICE_NAME" >/dev/null 2>&1 || true
    fi
}

uninstall() {
    stop_service
    if systemd_available; then
        systemctl --user disable "$SERVICE_NAME" >/dev/null 2>&1 || true
        systemctl --user daemon-reload >/dev/null 2>&1 || true
    fi
    rm -f "$UNIT_DIR/$SERVICE_NAME"
    rm -f "$BIN_DIR/nvda-pwr-notif"
    rm -rf "$CONFIG_DIR"
    echo "install: removed the service, $BIN_DIR/nvda-pwr-notif and $CONFIG_DIR"
    exit 0
}

case "${1:-}" in
    uninstall | --uninstall) uninstall ;;
esac

[ "$(uname -s)" = "Linux" ] || die "this installer supports Linux only"

case "$(uname -m)" in
    x86_64) ARCH="x86_64" ;;
    aarch64 | arm64) ARCH="aarch64" ;;
    *) die "unsupported architecture: $(uname -m)" ;;
esac

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

place_binary() {
    mkdir -p "$BIN_DIR"
    install -m755 "$1" "$BIN_DIR/.nvda-pwr-notif.new"
    mv -f "$BIN_DIR/.nvda-pwr-notif.new" "$BIN_DIR/nvda-pwr-notif"
}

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

    echo "install: installing release $tag (linux-$ARCH)"
    curl -fsSL "$url" -o "$TMPDIR/release.tar.gz" || return 1
    tar -xzf "$TMPDIR/release.tar.gz" -C "$TMPDIR" || return 1
    [ -f "$TMPDIR/nvda-pwr-notif" ] || return 1
    place_binary "$TMPDIR/nvda-pwr-notif"
}

build_from_source() {
    command -v cargo >/dev/null 2>&1 || die "no prebuilt release for this machine and cargo is not installed; install Rust via https://rustup.rs"
    command -v git >/dev/null 2>&1 || die "git is required to build from source"
    echo "install: no matching prebuilt release, building from source (this may take a few minutes)"
    git clone --depth 1 "$GIT_URL" "$TMPDIR/src" || die "clone failed"
    (cd "$TMPDIR/src" && cargo build --release) || die "cargo build failed"
    place_binary "$TMPDIR/src/target/release/nvda-pwr-notif"
}

stop_service

if ! install_from_release; then
    build_from_source
fi

BIN="$BIN_DIR/nvda-pwr-notif"
"$BIN" --version >/dev/null 2>&1 || die "$BIN does not run"
echo "install: $("$BIN" --version)"

if systemd_available; then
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
    systemctl --user daemon-reload >/dev/null 2>&1 || true
    systemctl --user enable "$SERVICE_NAME" >/dev/null 2>&1 || \
        echo "install: warning: could not enable the service; enable it manually"
    systemctl --user restart "$SERVICE_NAME" 2>/dev/null || \
        echo "install: warning: service did not start; check: journalctl --user -u $SERVICE_NAME"
    echo "install: systemd user service installed and started"
else
    echo "install: systemd user session not available"
    echo "install: start it manually or enable later with:"
    echo "  systemctl --user daemon-reload && systemctl --user enable --now $SERVICE_NAME"
fi

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "install: note: $BIN_DIR is not in your PATH" ;;
esac

echo "install: done"
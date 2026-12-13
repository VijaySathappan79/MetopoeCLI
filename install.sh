#!/usr/bin/env sh
# SNAKE // 3310 — installer for x86_64 Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/USERNAME/snake-3310/main/install.sh | bash
#
# Environment overrides:
#   SNAKE3310_VERSION=1.0.0     install a specific release tag
#   SNAKE3310_INSTALL_DIR=...   install somewhere other than ~/.local/bin
#   SNAKE3310_NO_PATH=1         do not edit shell startup files

set -eu

REPO="USERNAME/snake-3310"
VERSION="${SNAKE3310_VERSION:-latest}"
INSTALL_DIR="${SNAKE3310_INSTALL_DIR:-$HOME/.local/bin}"

PRIMARY_ASSET="snake3310-x86_64-unknown-linux-musl.tar.gz"
FALLBACK_ASSET="snake3310-x86_64-unknown-linux-gnu.tar.gz"

say() {
    printf '  %s\n' "$1"
}

fail() {
    printf '\n  INSTALL FAILED\n  %s\n\n' "$1" >&2
    exit 1
}

say "SNAKE // 3310"
say "the classic never dies."
printf '\n'

# ---------------------------------------------------------------------------
# Platform checks
# ---------------------------------------------------------------------------

case "$(uname -s)" in
    Linux) ;;
    Darwin)
        fail "macOS builds are not published yet. Build from source with: cargo install --path ."
        ;;
    *)
        fail "Unsupported operating system: $(uname -s). Linux x86_64 is supported."
        ;;
esac

case "$(uname -m)" in
    x86_64 | amd64) ;;
    *)
        fail "Unsupported architecture: $(uname -m). Linux x86_64 is supported."
        ;;
esac

command -v curl >/dev/null 2>&1 || fail "curl is required."
command -v tar >/dev/null 2>&1 || fail "tar is required."

if [ "$VERSION" = "latest" ]; then
    BASE_URL="https://github.com/$REPO/releases/latest/download"
else
    TAG="$VERSION"
    case "$TAG" in
        v*) ;;
        *) TAG="v$TAG" ;;
    esac
    BASE_URL="https://github.com/$REPO/releases/download/$TAG"
fi

TMP_DIR="$(mktemp -d 2>/dev/null || mktemp -d -t snake3310)"
cleanup() {
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT HUP INT TERM

ARCHIVE=""

download() {
    asset="$1"
    url="$BASE_URL/$asset"
    say "Trying $asset..."
    if curl -fL --proto '=https' --tlsv1.2 --retry 3 --retry-delay 1 \
        -H "User-Agent: snake3310-installer" \
        -o "$TMP_DIR/$asset" "$url" 2>/dev/null; then
        ARCHIVE="$TMP_DIR/$asset"
        return 0
    fi
    rm -f "$TMP_DIR/$asset"
    return 1
}

say "Release: $VERSION"
download "$PRIMARY_ASSET" || download "$FALLBACK_ASSET" || \
    fail "No release binary found at $BASE_URL. See https://github.com/$REPO/releases."

say "Unpacking..."
tar -xzf "$ARCHIVE" -C "$TMP_DIR" || fail "Could not unpack the release archive."

BINARY="$(find "$TMP_DIR" -type f -name snake3310 | head -n 1)"
[ -n "$BINARY" ] || fail "The release archive did not contain snake3310."

mkdir -p "$INSTALL_DIR" || fail "Could not create $INSTALL_DIR."
cp "$BINARY" "$INSTALL_DIR/snake3310" || fail "Could not install to $INSTALL_DIR."
chmod 755 "$INSTALL_DIR/snake3310"

# ---------------------------------------------------------------------------
# PATH
# ---------------------------------------------------------------------------

PATH_UPDATED=""
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        if [ "${SNAKE3310_NO_PATH:-0}" != "1" ]; then
            LINE="export PATH=\"$INSTALL_DIR:\$PATH\""
            for RC in "$HOME/.bashrc" "$HOME/.zshrc"; do
                if [ -f "$RC" ] && ! grep -Fq "$INSTALL_DIR" "$RC"; then
                    printf '\n# snake3310\n%s\n' "$LINE" >>"$RC"
                    PATH_UPDATED="$PATH_UPDATED $RC"
                fi
            done
            if [ -z "$PATH_UPDATED" ] && [ ! -f "$HOME/.profile" ]; then
                printf '\n# snake3310\n%s\n' "$LINE" >>"$HOME/.profile"
                PATH_UPDATED="$PATH_UPDATED $HOME/.profile"
            elif [ -z "$PATH_UPDATED" ] && ! grep -Fq "$INSTALL_DIR" "$HOME/.profile"; then
                printf '\n# snake3310\n%s\n' "$LINE" >>"$HOME/.profile"
                PATH_UPDATED="$PATH_UPDATED $HOME/.profile"
            fi
        fi
        ;;
esac

# ---------------------------------------------------------------------------
# Done
# ---------------------------------------------------------------------------

printf '\n'
printf '  Installed to %s/snake3310\n' "$INSTALL_DIR"
"$INSTALL_DIR/snake3310" --version 2>/dev/null || true

if [ -n "$PATH_UPDATED" ]; then
    printf '  Added %s to PATH in:%s\n' "$INSTALL_DIR" "$PATH_UPDATED"
    printf '  Open a new terminal (or source your shell rc) to use it.\n'
fi

printf '\n'
printf '  Start playing:  snake3310\n'
printf '\n'

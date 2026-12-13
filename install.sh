#!/usr/bin/env sh
# SNAKE // 3310 — installer for x86_64 Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.sh | bash
#
# Resolves the latest (or requested) published GitHub Release through the
# GitHub API, verifies that the expected Linux asset exists in that release,
# downloads it, verifies the downloaded size against the asset metadata, and
# installs the binary. No Rust toolchain is required.
#
# A release must actually be published first (see the Releases page).
# Maintainers publish one by pushing a version tag such as v1.0.0, which
# triggers .github/workflows/release.yml.
#
# Environment overrides:
#   METOPOE_VERSION=1.0.0     install a specific release tag
#   METOPOE_INSTALL_DIR=...   install somewhere other than ~/.local/bin
#   METOPOE_NO_PATH=1         do not edit shell startup files
#   METOPOE_API_BASE=...      GitHub API base URL (default https://api.github.com)
# (The old SNAKE3310_* spellings are still accepted as fallbacks.)

set -eu

REPO="VijaySathappan79/MetopoeCLI"
API_BASE="${METOPOE_API_BASE:-${SNAKE3310_API_BASE:-https://api.github.com}}"
VERSION="${METOPOE_VERSION:-${SNAKE3310_VERSION:-latest}}"
INSTALL_DIR="${METOPOE_INSTALL_DIR:-${SNAKE3310_INSTALL_DIR:-$HOME/.local/bin}}"

PRIMARY_ASSET="metopoe-x86_64-unknown-linux-gnu.tar.gz"
FALLBACK_ASSET="metopoe-x86_64-unknown-linux-musl.tar.gz"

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

TMP_DIR="$(mktemp -d 2>/dev/null || mktemp -d -t metopoe)"
cleanup() {
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT HUP INT TERM

# ---------------------------------------------------------------------------
# Resolve the release and verify the expected asset via the GitHub API
# ---------------------------------------------------------------------------

if [ "$VERSION" = "latest" ]; then
    API_URL="$API_BASE/repos/$REPO/releases/latest"
    RELEASE_PAGE="https://github.com/$REPO/releases/latest"
else
    TAG="$VERSION"
    case "$TAG" in
        v*) ;;
        *) TAG="v$TAG" ;;
    esac
    API_URL="$API_BASE/repos/$REPO/releases/tags/$TAG"
    RELEASE_PAGE="https://github.com/$REPO/releases/tag/$TAG"
fi

say "Release: $VERSION"
say "Looking up a Linux asset in https://github.com/$REPO/releases ..."

if ! curl -fsSL --proto '=https' --tlsv1.2 --retry 3 --retry-delay 1 \
    -H "User-Agent: metopoe-installer" \
    -H "Accept: application/vnd.github+json" \
    -o "$TMP_DIR/release.json" "$API_URL" 2>/dev/null; then
    fail "No published GitHub release was found for $REPO (requested: $VERSION), or the GitHub API could not be reached. A release must be published before the one-command installer can work: see https://github.com/$REPO/releases"
fi

# Prints "<browser_download_url> <size>" for the named asset, or nothing.
find_asset() {
    if command -v python3 >/dev/null 2>&1; then
        python3 - "$TMP_DIR/release.json" "$1" <<'PY'
import json, sys
with open(sys.argv[1]) as fh:
    release = json.load(fh)
for asset in release.get("assets", []):
    if asset.get("name") == sys.argv[2]:
        print("{} {}".format(asset.get("browser_download_url", ""), asset.get("size", "")))
        break
PY
    else
        asset_url="$(tr -d '\n' <"$TMP_DIR/release.json" | grep -o "\"browser_download_url\"[[:space:]]*:[[:space:]]*\"[^\"]*/$1\"" | head -n 1 | sed 's/.*"\(https*:\/\/[^"]*\)"/\1/')"
        if [ -n "$asset_url" ]; then
            printf '%s\n' "$asset_url"
        fi
    fi
}

ASSET_NAME=""
ASSET_URL=""
ASSET_SIZE=""

for candidate in "$PRIMARY_ASSET" "$FALLBACK_ASSET"; do
    say "Checking for $candidate..."
    result="$(find_asset "$candidate")"
    candidate_url="$(printf '%s' "$result" | awk '{print $1}')"
    candidate_size="$(printf '%s' "$result" | awk '{print $2}')"
    case "$candidate_url" in
        http://* | https://*)
            ASSET_NAME="$candidate"
            ASSET_URL="$candidate_url"
            ASSET_SIZE="$candidate_size"
            break
            ;;
    esac
done

[ -n "$ASSET_NAME" ] || fail "The requested release does not contain a Linux x86_64 asset ($PRIMARY_ASSET or $FALLBACK_ASSET). See $RELEASE_PAGE"

ARCHIVE="$TMP_DIR/$ASSET_NAME"

say "Downloading $ASSET_URL ..."
if ! curl -fL --proto '=https' --tlsv1.2 --retry 3 --retry-delay 1 \
    -H "User-Agent: metopoe-installer" \
    -o "$ARCHIVE" "$ASSET_URL" 2>/dev/null; then
    fail "Could not download $ASSET_URL"
fi

[ -s "$ARCHIVE" ] || fail "The downloaded file is empty."

case "$ASSET_SIZE" in
    '' | *[!0-9]*) ;;
    *)
        if [ "$ASSET_SIZE" -gt 0 ]; then
            actual_size="$(wc -c <"$ARCHIVE" | tr -d ' ')"
            [ "$actual_size" = "$ASSET_SIZE" ] || \
                fail "Downloaded file size mismatch (expected $ASSET_SIZE bytes, got $actual_size bytes). The download may be incomplete or corrupted; please retry."
        fi
        ;;
esac

say "Unpacking..."
tar -xzf "$ARCHIVE" -C "$TMP_DIR" || fail "Could not unpack the release archive."

BINARY="$(find "$TMP_DIR" -type f -name metopoe | head -n 1)"
[ -n "$BINARY" ] || fail "The release archive did not contain metopoe."

mkdir -p "$INSTALL_DIR" || fail "Could not create $INSTALL_DIR."
cp "$BINARY" "$INSTALL_DIR/metopoe" || fail "Could not install to $INSTALL_DIR."
chmod 755 "$INSTALL_DIR/metopoe"

# ---------------------------------------------------------------------------
# PATH
# ---------------------------------------------------------------------------

PATH_UPDATED=""
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        if [ "${METOPOE_NO_PATH:-${SNAKE3310_NO_PATH:-0}}" != "1" ]; then
            LINE="export PATH=\"$INSTALL_DIR:\$PATH\""
            for RC in "$HOME/.bashrc" "$HOME/.zshrc"; do
                if [ -f "$RC" ] && ! grep -Fq "$INSTALL_DIR" "$RC"; then
                    printf '\n# metopoe\n%s\n' "$LINE" >>"$RC"
                    PATH_UPDATED="$PATH_UPDATED $RC"
                fi
            done
            if [ -z "$PATH_UPDATED" ] && [ ! -f "$HOME/.profile" ]; then
                printf '\n# metopoe\n%s\n' "$LINE" >>"$HOME/.profile"
                PATH_UPDATED="$PATH_UPDATED $HOME/.profile"
            elif [ -z "$PATH_UPDATED" ] && ! grep -Fq "$INSTALL_DIR" "$HOME/.profile"; then
                printf '\n# metopoe\n%s\n' "$LINE" >>"$HOME/.profile"
                PATH_UPDATED="$PATH_UPDATED $HOME/.profile"
            fi
        fi
        ;;
esac

# ---------------------------------------------------------------------------
# Done
# ---------------------------------------------------------------------------

printf '\n'
printf '  Installed to %s/metopoe\n' "$INSTALL_DIR"
"$INSTALL_DIR/metopoe" --version 2>/dev/null || true

if [ -n "$PATH_UPDATED" ]; then
    printf '  Added %s to PATH in:%s\n' "$INSTALL_DIR" "$PATH_UPDATED"
    printf '  Open a new terminal (or source your shell rc) to use it.\n'
fi

printf '\n'
printf '  Start playing:  metopoe\n'
printf '\n'

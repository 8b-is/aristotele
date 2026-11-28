#!/usr/bin/env sh
set -eu

REPO="8b-is/aristotele"
BIN_DIR="${ARISTOTELE_INSTALL_DIR:-$HOME/.local/bin}"

log() {
    printf '[aristotele-install] %s\n' "$1"
}

detect_target() {
    os="$(uname -s)"
    arch="$(uname -m)"
    case "$os" in
        Darwin)
            case "$arch" in
                arm64|aarch64) echo "aarch64-apple-darwin" ;;
                x86_64|amd64) echo "x86_64-apple-darwin" ;;
                *) echo "unsupported" ;;
            esac
            ;;
        Linux)
            case "$arch" in
                x86_64|amd64) echo "x86_64-unknown-linux-musl" ;;
                arm64|aarch64) echo "aarch64-unknown-linux-musl" ;;
                *) echo "unsupported" ;;
            esac
            ;;
        *)
            echo "unsupported"
            ;;
    esac
}

verify_sha256() {
    file="$1"
    expected="$2"
    if [ -z "$expected" ]; then
        return 0
    fi
    if command -v shasum >/dev/null 2>&1; then
        actual="$(shasum -a 256 "$file" | awk '{print $1}')"
    elif command -v sha256sum >/dev/null 2>&1; then
        actual="$(sha256sum "$file" | awk '{print $1}')"
    else
        log "Warning: no shasum/sha256sum found; skipping digest verification"
        return 0
    fi
    if [ "$actual" != "$expected" ]; then
        log "Checksum mismatch for $file (expected $expected, got $actual)"
        return 1
    fi
    log "Verified SHA-256 checksum"
}

TARGET="$(detect_target)"
mkdir -p "$BIN_DIR"

INSTALLED=0
if [ "$TARGET" != "unsupported" ] && command -v curl >/dev/null 2>&1; then
    TAG=""
    if TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)" && [ -n "$TAG" ]; then
        ASSET="aristotele-${TAG}-${TARGET}.tar.gz"
        URL="https://github.com/$REPO/releases/download/${TAG}/${ASSET}"
        SUM_URL="https://github.com/$REPO/releases/download/${TAG}/SHA256SUMS.txt"
        TMP_DIR="$(mktemp -d)"
        trap 'rm -rf "$TMP_DIR"' EXIT INT TERM
        if curl -fsSL "$URL" -o "$TMP_DIR/$ASSET" 2>/dev/null; then
            EXPECTED=""
            if curl -fsSL "$SUM_URL" -o "$TMP_DIR/SHA256SUMS.txt" 2>/dev/null; then
                EXPECTED="$(grep " ${ASSET}\$" "$TMP_DIR/SHA256SUMS.txt" | awk '{print $1}' | head -n 1 || true)"
            fi
            if verify_sha256 "$TMP_DIR/$ASSET" "$EXPECTED"; then
                tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"
                if [ -f "$TMP_DIR/aristotele" ]; then
                    chmod +x "$TMP_DIR/aristotele"
                    mv "$TMP_DIR/aristotele" "$BIN_DIR/aristotele"
                    INSTALLED=1
                    log "Installed prebuilt $ASSET to $BIN_DIR/aristotele"
                fi
            fi
        fi
    fi
fi

if [ "$INSTALLED" -eq 0 ]; then
    if ! command -v cargo >/dev/null 2>&1; then
        log "No prebuilt release available for $(uname -s)/$(uname -m) and cargo not found."
        log "Install Rust via https://rustup.rs and re-run this script."
        exit 1
    fi
    log "Building aristotele from source via cargo..."
    cargo install --git "https://github.com/$REPO" aristotele-cli --force
    CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin/aristotele"
    if [ -f "$CARGO_BIN" ] && [ "$BIN_DIR/aristotele" != "$CARGO_BIN" ]; then
        cp "$CARGO_BIN" "$BIN_DIR/aristotele"
        chmod +x "$BIN_DIR/aristotele"
    fi
    INSTALLED=1
fi

case ":${PATH}:" in
    *":${BIN_DIR}:"*) ;;
    *)
        log "Add to your shell PATH: export PATH=\"$BIN_DIR:\$PATH\""
        ;;
esac

log "Bootstrapping default memory & verifying Sovereign BeeHive runtime..."
"$BIN_DIR/aristotele" setup --non-interactive
log "Ready! Run: aristotele app (Web Studio) | aristotele tui (Terminal UI) | aristotele doctor"

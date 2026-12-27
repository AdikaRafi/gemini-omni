#!/usr/bin/env sh
set -eu

REPO="AdikaRafi/gemini-omni"
INSTALL_DIR="${GEMINI_OMNI_INSTALL_DIR:-$HOME/.local/share/gemini-omni}"
VERSION="${GEMINI_OMNI_VERSION:-latest}"
NO_START="${GEMINI_OMNI_NO_START:-0}"
HEADLESS="${GEMINI_OMNI_HEADLESS:-0}"
SKIP_TAILSCALE="${GEMINI_OMNI_SKIP_TAILSCALE:-0}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Error: required command '$1' is missing." >&2
    exit 1
  fi
}

need_cmd curl
need_cmd tar

OS="$(uname -s)"
ARCH="$(uname -m)"
ASSET_NAME=""

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET_NAME="gemini-omni-macos-aarch64.tar.gz" ;;
      x86_64|amd64) ASSET_NAME="gemini-omni-macos-x86_64.tar.gz" ;;
      *)
        echo "Unsupported macOS architecture '$ARCH'." >&2
        echo "Please build from source using README.md: https://github.com/${REPO}#step-by-step-manual-installation" >&2
        exit 1
        ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64)
        if [ "$HEADLESS" = "1" ] || { [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; }; then
          ASSET_NAME="gemini-omni-linux-x86_64-headless.tar.gz"
        else
          ASSET_NAME="gemini-omni-linux-x86_64.tar.gz"
        fi
        ;;
      *)
        echo "Unsupported Linux architecture '$ARCH' for prebuilt binary." >&2
        echo "Please build from source using README.md: https://github.com/${REPO}#step-by-step-manual-installation" >&2
        exit 1
        ;;
    esac
    ;;
  *)
    echo "Unsupported OS '$OS' for install.sh. On Windows, use scripts/install.ps1." >&2
    exit 1
    ;;
esac

if [ "$VERSION" = "latest" ]; then
  BASE_URL="https://github.com/${REPO}/releases/latest/download"
  TAG_NAME="$(curl -fsSLI -o /dev/null -w '%{url_effective}' -H "User-Agent: gemini-omni-installer" "https://github.com/${REPO}/releases/latest" 2>/dev/null | sed -n 's|.*/releases/tag/\([^/?#]*\).*|\1|p' || true)"
  if [ -z "$TAG_NAME" ]; then
    TAG_NAME="latest"
  fi
else
  BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
  TAG_NAME="$VERSION"
fi

DOWNLOAD_URL="${BASE_URL}/${ASSET_NAME}"
SUMS_URL="${BASE_URL}/SHA256SUMS.txt"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

echo "[1/4] Downloading ${ASSET_NAME} (${TAG_NAME})..."
HTTP_CODE="$(curl -sSL -H "User-Agent: gemini-omni-installer" -o "$TMP_DIR/$ASSET_NAME" -w "%{http_code}" "$DOWNLOAD_URL")"
if [ "$HTTP_CODE" = "404" ]; then
  echo ""
  echo "Prebuilt release asset '${ASSET_NAME}' was not found for '${VERSION}'." >&2
  echo "Fall back to building from source using README.md:" >&2
  echo "  https://github.com/${REPO}#step-by-step-manual-installation" >&2
  exit 1
fi
if [ "$HTTP_CODE" != "200" ]; then
  echo "Failed to download ${ASSET_NAME} (HTTP $HTTP_CODE)." >&2
  exit 1
fi

SUM_HTTP_CODE="$(curl -sSL -H "User-Agent: gemini-omni-installer" -o "$TMP_DIR/SHA256SUMS.txt" -w "%{http_code}" "$SUMS_URL")"
if [ "$SUM_HTTP_CODE" = "200" ]; then
  EXPECTED_HASH="$(grep -E "[[:space:]]+\*?${ASSET_NAME}$" "$TMP_DIR/SHA256SUMS.txt" | head -n1 | awk '{print tolower($1)}')"
  if [ -z "$EXPECTED_HASH" ]; then
    echo "Error: checksum entry for '${ASSET_NAME}' not found in SHA256SUMS.txt." >&2
    exit 1
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL_HASH="$(sha256sum "$TMP_DIR/$ASSET_NAME" | awk '{print tolower($1)}')"
  elif command -v shasum >/dev/null 2>&1; then
    ACTUAL_HASH="$(shasum -a 256 "$TMP_DIR/$ASSET_NAME" | awk '{print tolower($1)}')"
  else
    echo "Error: neither sha256sum nor shasum is installed to verify download." >&2
    exit 1
  fi
  if [ "$ACTUAL_HASH" != "$EXPECTED_HASH" ]; then
    echo "Error: SHA256 mismatch for ${ASSET_NAME}! Expected ${EXPECTED_HASH}, got ${ACTUAL_HASH}." >&2
    exit 1
  fi
  echo "  SHA256 verified."
elif [ "$SUM_HTTP_CODE" = "404" ]; then
  echo "Warning: SHA256SUMS.txt not found in release; skipping checksum verification."
else
  echo "Failed to download SHA256SUMS.txt (HTTP $SUM_HTTP_CODE)." >&2
  exit 1
fi

echo "[2/4] Extracting to $INSTALL_DIR..."
if [ -f "$INSTALL_DIR/omni.pid" ]; then
  OLD_PID="$(cat "$INSTALL_DIR/omni.pid" 2>/dev/null || true)"
  if [ -n "$OLD_PID" ] && kill -0 "$OLD_PID" 2>/dev/null; then
    echo "  Stopping existing Gemini Omni daemon (PID=$OLD_PID)..."
    kill "$OLD_PID" 2>/dev/null || true
    sleep 1
  fi
fi

mkdir -p "$INSTALL_DIR" "$INSTALL_DIR/logs"
tar -xzf "$TMP_DIR/$ASSET_NAME" -C "$INSTALL_DIR"
chmod +x "$INSTALL_DIR/gemini-omni"

if [ "$OS" = "Darwin" ]; then
  xattr -d com.apple.quarantine "$INSTALL_DIR/gemini-omni" 2>/dev/null || true
fi

if mkdir -p "$HOME/.local/bin" 2>/dev/null; then
  ln -sf "$INSTALL_DIR/gemini-omni" "$HOME/.local/bin/gemini-omni"
  case ":${PATH}:" in
    *":$HOME/.local/bin:"*) ;;
    *) echo "Tip: add \$HOME/.local/bin to your PATH to run 'gemini-omni' from anywhere." ;;
  esac
fi

echo "[3/4] Checking Tailscale & Funnel..."
TS_BIN=""
if [ "$SKIP_TAILSCALE" != "1" ]; then
  if command -v tailscale >/dev/null 2>&1; then
    TS_BIN="$(command -v tailscale)"
  elif [ -x "/Applications/Tailscale.app/Contents/MacOS/Tailscale" ]; then
    TS_BIN="/Applications/Tailscale.app/Contents/MacOS/Tailscale"
  fi
  if [ -n "$TS_BIN" ]; then
    echo "  Tailscale detected: $TS_BIN"
    # Keep Tailscale from overriding local Wi-Fi/DNS (Funnel keeps working normally)
    if "$TS_BIN" status >/dev/null 2>&1; then
      if "$TS_BIN" set --accept-dns=false >/dev/null 2>&1; then
        echo "  Disabled Tailscale DNS override (--accept-dns=false) to keep local Wi-Fi/DNS fast."
      else
        echo "  Tip: Run 'tailscale set --accept-dns=false' if Tailscale slows down your local Wi-Fi/DNS."
      fi
    else
      echo "  Tip: After signing in to Tailscale, run 'tailscale set --accept-dns=false' so Tailscale does not slow down local Wi-Fi/DNS."
    fi
  else
    echo "  Tailscale not found yet. To expose Gemini Omni MCP over HTTPS (Funnel):"
    if [ "$OS" = "Darwin" ]; then
      echo "    brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up"
    else
      echo "    curl -fsSL https://tailscale.com/install.sh | sh && sudo tailscale up"
    fi
  fi
fi

echo ""
echo "Installed Gemini Omni (${TAG_NAME}) to: $INSTALL_DIR"
echo "Extension folder (load unpacked in Chrome/Brave/Edge): $INSTALL_DIR/extension"

echo "[4/4] Starting daemon..."
if [ "$NO_START" != "1" ]; then
  if [ "$SKIP_TAILSCALE" = "1" ]; then
    nohup "$INSTALL_DIR/gemini-omni" serve --data-dir "$INSTALL_DIR" --tunnel none >"$INSTALL_DIR/logs/daemon.log" 2>&1 &
  else
    nohup "$INSTALL_DIR/gemini-omni" serve --data-dir "$INSTALL_DIR" --tunnel tailscale --tunnel-expose public >"$INSTALL_DIR/logs/daemon.log" 2>&1 &
  fi
  NEW_PID=$!
  echo "$NEW_PID" > "$INSTALL_DIR/omni.pid"
  sleep 3
  if kill -0 "$NEW_PID" 2>/dev/null; then
    echo "Started gemini-omni (PID=$NEW_PID)."
    echo "  Dashboard  : http://127.0.0.1:8768/"
    echo "  Gateway    : http://127.0.0.1:8081/v1"
    echo "  MCP Health : http://127.0.0.1:8767/health"
    if [ -f "$INSTALL_DIR/public-url.txt" ]; then
      PUB_URL="$(cat "$INSTALL_DIR/public-url.txt" 2>/dev/null || true)"
      if [ -n "$PUB_URL" ]; then
        echo "  MCP Funnel : $PUB_URL"
      fi
    fi
    echo "  Logs       : $INSTALL_DIR/logs/daemon.log"
    echo "  Stop       : kill \$(cat \"$INSTALL_DIR/omni.pid\")"
  else
    echo "Daemon exited early. Check $INSTALL_DIR/logs/daemon.log" >&2
    exit 1
  fi
else
  echo "To start later:"
  echo "  \"$INSTALL_DIR/gemini-omni\" serve --data-dir \"$INSTALL_DIR\" --tunnel tailscale --tunnel-expose public"
fi

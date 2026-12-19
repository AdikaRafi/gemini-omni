#!/usr/bin/env sh
set -eu

REPO="AdikaRafi/gemini-omni"
INSTALL_DIR="${GEMINI_OMNI_INSTALL_DIR:-$HOME/.local/share/gemini-omni}"
VERSION="${GEMINI_OMNI_VERSION:-latest}"
NO_START="${GEMINI_OMNI_NO_START:-0}"
HEADLESS="${GEMINI_OMNI_HEADLESS:-0}"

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

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET_BASE="gemini-omni-macos-aarch64" ;;
      x86_64|amd64)  ASSET_BASE="gemini-omni-macos-x86_64" ;;
      *)
        echo "Unsupported macOS architecture: $ARCH. Build from source using README.md." >&2
        exit 1
        ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64)
        if [ "$HEADLESS" = "1" ]; then
          ASSET_BASE="gemini-omni-linux-x86_64-headless"
        elif [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
          echo "No DISPLAY/WAYLAND_DISPLAY detected; selecting headless build (set GEMINI_OMNI_HEADLESS=0 to force desktop)."
          ASSET_BASE="gemini-omni-linux-x86_64-headless"
        else
          ASSET_BASE="gemini-omni-linux-x86_64"
        fi
        ;;
      *)
        echo "Unsupported Linux architecture: $ARCH for prebuilt binaries. Build from source using README.md." >&2
        exit 1
        ;;
    esac
    ;;
  *)
    echo "Unsupported OS '$OS'. On Windows, run scripts/install.ps1 in PowerShell." >&2
    exit 1
    ;;
esac

ASSET_NAME="${ASSET_BASE}.tar.gz"
if [ "$VERSION" = "latest" ]; then
  API_URL="https://api.github.com/repos/${REPO}/releases/latest"
else
  API_URL="https://api.github.com/repos/${REPO}/releases/tags/${VERSION}"
fi

echo "Checking GitHub Releases for ${REPO} (${VERSION})..."
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

HTTP_CODE="$(curl -sSL -H "User-Agent: gemini-omni-installer" -o "$TMP_DIR/release.json" -w "%{http_code}" "$API_URL")"
if [ "$HTTP_CODE" = "404" ]; then
  echo ""
  echo "No prebuilt GitHub Release is published yet for '${VERSION}'." >&2
  echo "Fall back to building from source using README.md:" >&2
  echo "  https://github.com/${REPO}#step-by-step-manual-installation" >&2
  exit 1
fi
if [ "$HTTP_CODE" != "200" ]; then
  echo "Failed to fetch release metadata (HTTP $HTTP_CODE)." >&2
  exit 1
fi

TAG_NAME="$(grep -m1 '"tag_name"' "$TMP_DIR/release.json" | sed -E 's/.*"tag_name"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/')"
DOWNLOAD_URL="$(grep -oE "\"browser_download_url\"[[:space:]]*:[[:space:]]*\"[^\"]*/${ASSET_NAME}\"" "$TMP_DIR/release.json" | head -n1 | sed -E 's/.*"([^"]+)"$/\1/')"
SUMS_URL="$(grep -oE '"browser_download_url"[[:space:]]*:[[:space:]]*"[^"]*/SHA256SUMS\.txt"' "$TMP_DIR/release.json" | head -n1 | sed -E 's/.*"([^"]+)"$/\1/')"

if [ -z "$DOWNLOAD_URL" ]; then
  echo "Release ${TAG_NAME:-unknown} does not include '${ASSET_NAME}'." >&2
  echo "Fall back to building from source: https://github.com/${REPO}#step-by-step-manual-installation" >&2
  exit 1
fi

echo "Downloading ${ASSET_NAME} (${TAG_NAME:-unknown})..."
curl -fsSL -H "User-Agent: gemini-omni-installer" -o "$TMP_DIR/$ASSET_NAME" "$DOWNLOAD_URL"

if [ -n "$SUMS_URL" ]; then
  curl -fsSL -H "User-Agent: gemini-omni-installer" -o "$TMP_DIR/SHA256SUMS.txt" "$SUMS_URL"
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
  echo "SHA256 verified."
else
  echo "Warning: SHA256SUMS.txt not found in release; skipping checksum verification."
fi

# Stop previously running instance if omni.pid exists
if [ -f "$INSTALL_DIR/omni.pid" ]; then
  OLD_PID="$(cat "$INSTALL_DIR/omni.pid" 2>/dev/null || true)"
  if [ -n "$OLD_PID" ] && kill -0 "$OLD_PID" 2>/dev/null; then
    echo "Stopping existing Gemini Omni daemon (PID=$OLD_PID)..."
    kill "$OLD_PID" 2>/dev/null || true
    sleep 1
  fi
fi

mkdir -p "$INSTALL_DIR" "$INSTALL_DIR/logs"
echo "Extracting to $INSTALL_DIR (existing omni.db/config.json/tokens are preserved)..."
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

echo ""
echo "Installed Gemini Omni ${TAG_NAME:-} to: $INSTALL_DIR"
echo "Extension folder (load unpacked in Chrome/Brave/Edge): $INSTALL_DIR/extension"

if [ "$NO_START" != "1" ]; then
  echo ""
  echo "Starting Gemini Omni in the background..."
  nohup "$INSTALL_DIR/gemini-omni" serve --data-dir "$INSTALL_DIR" >"$INSTALL_DIR/logs/daemon.log" 2>&1 &
  NEW_PID=$!
  echo "$NEW_PID" > "$INSTALL_DIR/omni.pid"
  sleep 2
  if kill -0 "$NEW_PID" 2>/dev/null; then
    echo "Started gemini-omni (PID=$NEW_PID)."
    echo "  Dashboard : http://127.0.0.1:8768/"
    echo "  Gateway   : http://127.0.0.1:8081/v1"
    echo "  MCP Health: http://127.0.0.1:8767/health"
    echo "  Logs      : $INSTALL_DIR/logs/daemon.log"
    echo "  Stop      : kill \$(cat \"$INSTALL_DIR/omni.pid\")"
  else
    echo "Daemon exited early. Check $INSTALL_DIR/logs/daemon.log" >&2
    exit 1
  fi
else
  echo ""
  echo "To start later:"
  echo "  \"$INSTALL_DIR/gemini-omni\" serve --data-dir \"$INSTALL_DIR\""
fi

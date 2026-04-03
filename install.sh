#!/usr/bin/env bash

set -euo pipefail
IFS=$'\n\t'

# ── Colors ─────────────────────────────────────────────────────────────────────
RED='\033[1;31m'
GREEN='\033[1;32m'
YELLOW='\033[1;33m'
BLUE='\033[1;34m'
CYAN='\033[1;36m'
BOLD='\033[1m'
NC='\033[0m'

log_header()  { echo -e "\n${CYAN}${BOLD}>>> $1${NC}"; }
log_info()    { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[DONE]${NC} $1"; }
log_warn()    { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error()   { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

INSTALL_BIN="/usr/local/bin/socks-cli"
REPO="theany-org/socks-cli"
REPO_URL="https://github.com/${REPO}"
TMP_DIR=""

cleanup() {
  [[ -n "${TMP_DIR:-}" && -d "${TMP_DIR:-}" ]] && rm -rf "$TMP_DIR"
}
trap cleanup EXIT

# ── Banner ─────────────────────────────────────────────────────────────────────
echo -e "${CYAN}${BOLD}"
echo "  ____             _         ____  _   _ ___"
echo " / ___|  ___   ___| | _____  | __ )| | | |_ _|"
echo " \___ \ / _ \ / __| |/ / __| |  _ \| | | || |"
echo "  ___) | (_) | (__|   <\__ \ | |_) | |_| || |"
echo " |____/ \___/ \___|_|\_\___/ |____/ \___/|___|"
echo -e "       Dante SOCKS5 Proxy Manager${NC}"
echo -e "${CYAN}──────────────────────────────────────────${NC}"

# ── Root check ─────────────────────────────────────────────────────────────────
if [[ "${EUID}" -ne 0 ]]; then
  log_error "Run this script as root: sudo bash install.sh"
fi

# ── OS check ──────────────────────────────────────────────────────────────────
if [[ ! -f /etc/os-release ]]; then
  log_error "Cannot detect OS (/etc/os-release missing)."
fi
# shellcheck disable=SC1091
. /etc/os-release
log_info "Detected OS: ${PRETTY_NAME:-${ID:-unknown}}"

# ── Architecture → asset name ─────────────────────────────────────────────────
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64)       ASSET="socks-cli-linux-amd64" ;;
  aarch64|arm64)      ASSET="socks-cli-linux-arm64"  ;;
  *)
    log_warn "No pre-built binary for arch: ${ARCH}. Will build from source."
    ASSET=""
    ;;
esac

# ── Minimal dependencies ──────────────────────────────────────────────────────
log_header "Installing System Dependencies"
PM=""
if command -v apt-get >/dev/null 2>&1; then PM="apt"
elif command -v dnf    >/dev/null 2>&1; then PM="dnf"
elif command -v yum    >/dev/null 2>&1; then PM="yum"
else log_error "No supported package manager found (apt / dnf / yum)."; fi

if [[ "$PM" == "apt" ]]; then
  apt-get update -y -qq
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq curl ca-certificates
elif [[ "$PM" == "dnf" ]]; then
  dnf -y -q install curl ca-certificates
else
  yum -y -q install curl ca-certificates
fi
log_success "Dependencies ready."

# ── Try downloading pre-built release binary ───────────────────────────────────
if [[ -n "$ASSET" ]]; then
  log_header "Downloading Pre-built Binary"

  LATEST_TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | grep '"tag_name"' | head -n1 | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/')"

  if [[ -z "${LATEST_TAG:-}" ]]; then
    log_warn "Could not fetch latest release tag. Falling back to build from source."
    ASSET=""
  else
    log_info "Latest release: ${LATEST_TAG}"
    DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${LATEST_TAG}/${ASSET}"
    TMP_DIR="$(mktemp -d /tmp/socks-cli-install.XXXXXX)"

    if curl -fSL --progress-bar -o "${TMP_DIR}/socks-cli" "$DOWNLOAD_URL"; then
      chmod +x "${TMP_DIR}/socks-cli"
      cp -f "${TMP_DIR}/socks-cli" "$INSTALL_BIN"
      log_success "Installed ${LATEST_TAG} to ${INSTALL_BIN}"
    else
      log_warn "Download failed. Falling back to build from source."
      ASSET=""
    fi
  fi
fi

# ── Fallback: build from source ───────────────────────────────────────────────
if [[ -z "$ASSET" ]]; then
  log_header "Building from Source"

  # Extra build deps
  if [[ "$PM" == "apt" ]]; then
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
      git build-essential pkg-config libssl-dev
  elif [[ "$PM" == "dnf" ]]; then
    dnf -y -q install git gcc openssl-devel
  else
    yum -y -q install git gcc openssl-devel
  fi

  # Rust
  CARGO_BIN="${HOME}/.cargo/bin/cargo"
  if command -v cargo >/dev/null 2>&1; then
    CARGO_BIN="$(command -v cargo)"
    log_info "Rust already installed: $(cargo --version)"
  elif [[ -x "$CARGO_BIN" ]]; then
    log_info "Rust found: $($CARGO_BIN --version)"
  else
    log_info "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --profile minimal 2>&1 | tail -n5
    CARGO_BIN="${HOME}/.cargo/bin/cargo"
    [[ -x "$CARGO_BIN" ]] || log_error "Rust installation failed."
    log_success "Rust installed: $($CARGO_BIN --version)"
  fi

  TMP_DIR="$(mktemp -d /tmp/socks-cli-build.XXXXXX)"
  git clone --depth 1 "$REPO_URL" "${TMP_DIR}/socks-cli" 2>&1 | tail -n3
  cd "${TMP_DIR}/socks-cli"

  log_info "Compiling... (this may take a minute)"
  "$CARGO_BIN" build --release 2>&1 \
    | grep -E '^(error|Compiling socks-cli|Finished)' || true

  BINARY="${TMP_DIR}/socks-cli/target/release/socks-cli"
  [[ -x "$BINARY" ]] || log_error "Build failed — binary not found."
  cp -f "$BINARY" "$INSTALL_BIN"
  chmod 755 "$INSTALL_BIN"
  log_success "Built and installed to ${INSTALL_BIN}"
fi

# ── Check danted ──────────────────────────────────────────────────────────────
log_header "Checking Dante Installation"
if command -v danted >/dev/null 2>&1 \
  || (command -v dpkg >/dev/null 2>&1 && dpkg -l dante-server 2>/dev/null | grep -q '^ii'); then
  log_success "dante-server is installed."
else
  log_warn "dante-server not found. Install it with:"
  log_warn "  sudo apt-get install -y dante-server"
  log_warn "Then configure /etc/danted.conf before running socks-cli."
fi

if [[ ! -f /etc/danted.conf ]]; then
  log_warn "/etc/danted.conf not found — Config tab will show an error until Dante is configured."
fi

# ── Done ──────────────────────────────────────────────────────────────────────
echo -e "\n${CYAN}══════════════════════════════════════════${NC}"
echo -e " ${GREEN}${BOLD}    INSTALLATION COMPLETE!${NC}"
echo -e "${CYAN}══════════════════════════════════════════${NC}"
echo -e "${BOLD}Run the panel:${NC}"
echo -e "  ${YELLOW}>${NC} sudo socks-cli"
echo ""
echo -e "${BOLD}Install Dante (if not already):${NC}"
echo -e "  ${YELLOW}>${NC} sudo apt-get install -y dante-server"
echo ""
echo -e "${BOLD}Test your proxy:${NC}"
echo -e "  ${YELLOW}>${NC} curl -x socks5://user:pass@YOUR_IP:1080 https://ifconfig.me"
echo -e "${CYAN}══════════════════════════════════════════${NC}\n"

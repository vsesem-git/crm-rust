#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

if [[ ${EUID} -eq 0 ]]; then
    SUDO=()
else
    SUDO=(sudo)
fi

needs_packages=false
if ! command -v gcc >/dev/null 2>&1 || ! command -v curl >/dev/null 2>&1 || ! command -v pkg-config >/dev/null 2>&1; then
    needs_packages=true
fi
if [[ ! -f /usr/include/openssl/ssl.h && ! -f /usr/local/include/openssl/ssl.h ]]; then
    if ! command -v pkg-config >/dev/null 2>&1 || ! pkg-config --exists openssl; then
        needs_packages=true
    fi
fi

if [[ ${needs_packages} == true ]]; then
    echo "Installing system build dependencies…"
    if command -v apt-get >/dev/null 2>&1; then
        "${SUDO[@]}" apt-get update
        "${SUDO[@]}" apt-get install -y curl build-essential pkg-config libssl-dev
    elif command -v apk >/dev/null 2>&1; then
        "${SUDO[@]}" apk add --no-cache curl gcc musl-dev pkgconf openssl-dev
    elif command -v dnf >/dev/null 2>&1; then
        "${SUDO[@]}" dnf install -y curl gcc make pkgconf-pkg-config openssl-devel
    elif command -v yum >/dev/null 2>&1; then
        "${SUDO[@]}" yum install -y curl gcc make pkgconf-pkg-config openssl-devel
    else
        echo "No supported package manager found. Install gcc, curl, pkg-config and OpenSSL headers." >&2
        exit 1
    fi
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Installing Rust toolchain with rustup…"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    # rustup is installed for the current user, including when this script uses sudo for packages.
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
fi
export PATH="$HOME/.cargo/bin:$PATH"

echo "Checking the project…"
cargo check

if ! cargo clippy --version >/dev/null 2>&1; then
    if command -v rustup >/dev/null 2>&1; then
        rustup component add clippy
    else
        echo "Clippy is not installed and rustup is unavailable." >&2
        exit 1
    fi
fi

echo "Running Clippy…"
cargo clippy --all-targets

echo "Running integration tests…"
cargo test

echo "Building release binary…"
cargo build --release

CONTAINER_IP="$(hostname -I 2>/dev/null | awk '{print $1}' || true)"
if [[ -z ${CONTAINER_IP} ]]; then
    CONTAINER_IP="$(hostname -i 2>/dev/null | awk '{print $1}' || true)"
fi
if [[ -z ${CONTAINER_IP} ]]; then
    CONTAINER_IP="127.0.0.1"
fi

printf '\n\033[1;32m============================================================\033[0m\n'
printf '\033[1;32m  CRM demo is ready! Open: http://%s:3000\033[0m\n' "${CONTAINER_IP}"
printf '\033[1;32m  Listening on 0.0.0.0:3000 · data is stored in memory\033[0m\n'
printf '\033[1;32m============================================================\033[0m\n\n'

exec ./target/release/crm-rust

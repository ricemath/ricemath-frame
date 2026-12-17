#!/usr/bin/env bash
# Install every tool and Rust target the gate prerequisite block requires.
# Downloads stay in this workflow script.
set -euo pipefail
cd "$(dirname "$0")/../.."
export DEBIAN_FRONTEND=noninteractive

sudo apt-get update
sudo apt-get install -y \
  build-essential \
  gcc-aarch64-linux-gnu \
  qemu-user \
  clang-tidy \
  cppcheck \
  gcc-mingw-w64-x86-64 \
  gfortran \
  gnucobol \
  libffi-platypus-perl \
  octave-dev \
  libperl-critic-perl \
  libtest2-suite-perl \
  octave \
  perl \
  perltidy \
  python3-pip \
  r-base \
  r-cran-testthat \
  wine \
  wine64

rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3

python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 \
  fpm==0.14.0 \
  pytest==9.2.0 \
  miss_hit==0.9.44 \
  maturin==1.9.6 \
  setuptools==80.9.0 \
  wheel==0.45.1

# eslint, prettier, typescript-eslint and @types/node are prerequisite tools.
# The gate finds them under RICEMATH_JS_TOOLS.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
mkdir -p "$JS_TOOLS"
if [ ! -f "$JS_TOOLS/package.json" ]; then
  npm init -y --prefix "$JS_TOOLS" >/dev/null
fi
npm install --prefix "$JS_TOOLS" \
  typescript@5.9.3 \
  eslint@9.39.5 \
  prettier@3.10.1 \
  typescript-eslint@8.74.0 \
  @types/node@22.20.7

export GOTOOLCHAIN=local
export GOBIN="${HOME}/go/bin"
mkdir -p "$GOBIN"
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

# The gate builds offline: fetch the crates of every Cargo.lock of the repository.
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
while IFS= read -r lock; do
  cargo fetch --locked --manifest-path "$(dirname "$lock")/Cargo.toml"
done < <(git ls-files '*/Cargo.lock')

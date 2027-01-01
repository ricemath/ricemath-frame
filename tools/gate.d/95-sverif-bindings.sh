#!/usr/bin/env bash
# The earlier language steps build the three artifacts needed by the fresh cross-run.
set -euo pipefail
RICEMATH_SVERIF_BINDINGS=1 nice -n 10 cargo test --offline --locked -j 2 --test sverif bindings:: -- --nocapture

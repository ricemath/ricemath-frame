Plan: rewrite wasm/js/README.md (npm page), add wasm/tests/readme.mjs, call it in tools/gate.sh, edit docs/wasm.md and README.md.
The test stages frame.js and the .wasm file in a temp node_modules and runs the Node example from the README.

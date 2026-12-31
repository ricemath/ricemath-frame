step "functions of the C header in each language: self-test and check"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "names in the compiled C library and in the header"
cargo build --offline --locked $J --release -p ricemath-frame-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_frame_capi.so

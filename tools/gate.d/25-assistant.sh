step "assistant descriptions: checker self-test, examples and question search"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so" \
  python3 tools/check_assistant.py pyrmathframe --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so" \
  python3 tools/check_assistant.py pyrmathframe

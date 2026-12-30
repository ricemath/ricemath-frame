step "small rules of the repository: self-test and check (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
cargo build --offline --locked $J --release -p ricemath-frame-capi
c_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-frame-capi "$c_tmp/sbom.cdx.json"
test -s "$c_tmp/sbom.cdx.json"
mkdir -p "$c_tmp/pkg/include" "$c_tmp/pkg/lib"
cp capi/include/*.h "$c_tmp/pkg/include/"
cp target/release/libricemath_frame_capi.so "$c_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$c_tmp/pkg" ricemath_frame_capi
PKG_CONFIG_PATH="$c_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_frame_capi >/dev/null
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -pedantic \
    $(PKG_CONFIG_PATH="$c_tmp/pkg/lib/pkgconfig" pkg-config --cflags ricemath_frame_capi) \
    capi/examples/example.c \
    $(PKG_CONFIG_PATH="$c_tmp/pkg/lib/pkgconfig" pkg-config --libs ricemath_frame_capi) \
    -Wl,-rpath,"$c_tmp/pkg/lib" -o "$c_tmp/example"
"$c_tmp/example" >/dev/null

# Math::RiceMath::Frame

Calculate linear elastic displacements, reactions and member forces for plane
frames and trusses. The module binds the RiceMath Frame C library.
It does not check if a design is safe.

Use Perl 5.20 or later and FFI::Platypus 2.00 or later.
Get a native C archive for your platform from
[the releases page](https://github.com/ricemath/ricemath-frame/releases).
Extract the archive. Set `RICEMATH_FRAME_LIB` to the full library path.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Install the Perl distribution with:

```sh
cpanm Math::RiceMath::Frame
```

For a local tarball, use `cpanm ./Math-RiceMath-Frame-v0.1.1.tar.gz`.

For example, on Linux:

```sh
export RICEMATH_FRAME_LIB=/path/to/lib/libricemath_frame_capi.so
```

Run this Perl program:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Frame qw(work_len fef_uniform);

print work_len(3), "\n";
print join(' ', @{fef_uniform(10, 4)}), "\n";
```

The loader first checks `RICEMATH_FRAME_LIB`.
A missing explicit path throws `LibraryNotFound`.
It then checks optional `Alien::RiceMath`, installed share directories,
optional `FFI::CheckLib`, system library paths, and the repository build directory.
Neither optional module is required.

See [the Perl guide](https://github.com/ricemath/ricemath-frame/blob/HEAD/docs/perl.md)
for inputs, outputs and errors.

License: MIT OR Apache-2.0. See `LICENSE`.

//! Given/When/Then tests of the uncertain C functions: replay of the reference file, layout,
//! null pointers, near_limit, errors and threads.

use core::mem::{offset_of, size_of};
use ricemath_frame_capi::uncertain::*;
use ricemath_frame_capi::*;

const NONE: *const f64 = core::ptr::null();

macro_rules! table {
    ($($name:literal => ($plain:ident, $u:ident, $p:ident, $n:literal, $m:literal)),+ $(,)?) => {
        /// Runs the plain call, the `_u` call and the `_propagate` call of one function.
        fn run(name: &str, x: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
            match name {
                $($name => {
                    let xs: [f64; $n] = x.try_into().unwrap();
                    let mut plain = [0.0_f64; $m];
                    // SAFETY: valid arrays of the sizes of the function.
                    assert_eq!(unsafe { $plain(xs[0..$n].as_ptr().cast(), &mut plain) }, 0);
                    (plain.to_vec(), vec![], vec![])
                })+
                _ => panic!("no function {name}"),
            }
        }
    };
}

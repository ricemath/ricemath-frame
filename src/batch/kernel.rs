//! Scalar lane execution. Scalar functions define operation order and error precedence.

use crate::{Error, Float};

pub(super) fn run<T: Float>(
    mut lanes: impl Iterator<Item = Result<[T; 6], Error>>,
    out: &mut [Result<[T; 6], Error>],
) {
    let mut buffer = [Err(Error::NoValue); 64];
    for chunk in out.chunks_mut(64) {
        for (slot, value) in buffer.iter_mut().zip(lanes.by_ref().take(chunk.len())) {
            *slot = value;
        }
        for (slot, value) in chunk.iter_mut().zip(buffer) {
            *slot = value;
        }
    }
}

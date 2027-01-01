use ricemath_frame::*;
#[test]
fn scratch() {
    println!("F64 {:?}", fef_uniform(-10.0_f64, 4.0));
    println!("F32 {:?}", fef_uniform_f32(-10.0_f32, 4.0_f32));
    println!("RAT {:?}", fef_uniform_ratio(-10_i32, 4_i32));
    println!("RAT2 {:?}", fef_uniform_ratio((-1_i64, 2_i64), 4_i32));
}

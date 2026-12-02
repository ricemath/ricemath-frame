//! Concurrent C calls replay all solve, thermal, and released-stiffness rows in both precisions.
#[cfg(test)]
mod tests {
use ricemath_frame::{Float, work_len};
use ricemath_frame_capi::*;

fn int<T: Float>(v: T) -> usize {
    v.to_f64().to_string().parse().unwrap()
}
fn dirty() -> RmFrameErrorDetail {
    RmFrameErrorDetail {
        code: -1,
        set: 31,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [65; 32],
        reason: [65; 128],
    }
}
macro_rules! select64 {
    ($a:ident, $b:ident) => {
        $a
    };
}
macro_rules! select32 {
    ($a:ident, $b:ident) => {
        $b
    };
}
macro_rules! precision {
    ($module:ident, $t:ty, $select:ident) => {
        mod $module {
            use super::*;
            type T = $t;
            fn bits(a: &[T]) -> Vec<u64> {
                a.iter().map(|v| u64::from(v.to_bits())).collect()
            }
            pub(super) fn call(name: &str, args: &str) -> (i32, Vec<u64>, RmFrameErrorDetail) {
                let a: Vec<T> = args
                    .split(',')
                    .map(|v| T::from_f64(v.parse::<f64>().unwrap()))
                    .collect();
                let mut detail = dirty();
                let (code, output) = match name {
                    "fef_thermal" => {
                        let mut out = [T::from_f64(91.0); 6];
                        // SAFETY: output and detail are disjoint, aligned, live writable values.
                        let code = unsafe {
                            $select!(rm_frame_fef_thermal, rm_frame_fef_thermal_f32)(
                                a[1],
                                a[2],
                                a[3],
                                a[4],
                                a[5],
                                a[6],
                                a[7],
                                &mut out,
                                &mut detail,
                            )
                        };
                        (code, bits(&out))
                    }
                    "released_local_stiffness" => {
                        let mut out = [[T::from_f64(91.0); 6]; 6];
                        // SAFETY: matrix and detail are disjoint, aligned, live writable values.
                        let code = unsafe {
                            $select!(
                                rm_frame_released_local_stiffness,
                                rm_frame_released_local_stiffness_f32
                            )(
                                a[1],
                                a[2],
                                a[3],
                                a[4],
                                i32::try_from(int(a[5])).unwrap(),
                                &mut out,
                                &mut detail,
                            )
                        };
                        (code, out.iter().flat_map(|r| bits(r)).collect())
                    }
                    "truss_solve" | "frame_solve" => solve(&a, name == "frame_solve", &mut detail),
                    _ => panic!("unexpected function {name}"),
                };
                (code, output, detail)
            }
            fn solve(a: &[T], frame: bool, detail: &mut RmFrameErrorDetail) -> (i32, Vec<u64>) {
                let widths: &[usize] = if frame {
                    &[2, 6, 7, 4, 7]
                } else {
                    &[2, 4, 5, 3]
                };
                let mut pos = 2 + widths.len();
                let g: Vec<_> = widths
                    .iter()
                    .enumerate()
                    .map(|(k, w)| {
                        let n = int(a[2 + k]) * w;
                        let part = &a[pos..pos + n];
                        pos += n;
                        part
                    })
                    .collect();
                assert_eq!(pos, a.len());
                let nodes: Vec<[T; 2]> = g[0].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                let bars: Vec<_> = if frame {
                    Vec::new()
                } else {
                    g[1].chunks_exact(4)
                        .map(|b| RmFrameBar {
                            start: int(b[0]),
                            end: int(b[1]),
                            e: b[2],
                            area: b[3],
                        })
                        .collect()
                };
                let members: Vec<_> = if frame {
                    g[1].chunks_exact(6)
                        .map(|m| RmFrameMember {
                            start: int(m[0]),
                            end: int(m[1]),
                            e: m[2],
                            area: m[3],
                            inertia: m[4],
                            release: i32::try_from(int(m[5])).unwrap(),
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let supports: Vec<_> = g[2]
                    .chunks_exact(if frame { 7 } else { 5 })
                    .map(|s| RmFrameSupport {
                        node: int(s[0]),
                        fix: [
                            i32::try_from(int(s[1])).unwrap(),
                            i32::try_from(int(s[2])).unwrap(),
                            if frame {
                                i32::try_from(int(s[3])).unwrap()
                            } else {
                                0
                            },
                        ],
                        spring: if frame {
                            [s[4], s[5], s[6]]
                        } else {
                            [s[3], s[4], 0.0]
                        },
                    })
                    .collect();
                let loads: Vec<_> = g[3]
                    .chunks_exact(if frame { 4 } else { 3 })
                    .map(|l| RmFrameNodalLoad {
                        node: int(l[0]),
                        force: [l[1], l[2], if frame { l[3] } else { 0.0 }],
                    })
                    .collect();
                let member_loads: Vec<_> = if frame {
                    g[4].chunks_exact(7)
                        .map(|l| RmFrameMemberLoad {
                            member: int(l[0]),
                            fef: l[1..7].try_into().unwrap(),
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let n = nodes.len() * if frame { 3 } else { 2 };
                let (mut w, mut u, mut r) = (
                    vec![T::from_f64(91.0); work_len(n)],
                    vec![T::from_f64(91.0); n],
                    vec![T::from_f64(91.0); n],
                );
                let code = if frame {
                    let model = RmFrameFrame {
                        nodes: nodes.as_ptr(),
                        n_nodes: nodes.len(),
                        members: members.as_ptr(),
                        n_members: members.len(),
                        supports: supports.as_ptr(),
                        n_supports: supports.len(),
                        loads: loads.as_ptr(),
                        n_loads: loads.len(),
                        member_loads: member_loads.as_ptr(),
                        n_member_loads: member_loads.len(),
                    };
                    // SAFETY: model arrays live through the call; work, displacement, reaction, and detail do not overlap.
                    unsafe {
                        $select!(rm_frame_frame_solve, rm_frame_frame_solve_f32)(
                            &model,
                            w.as_mut_ptr(),
                            w.len(),
                            u.as_mut_ptr(),
                            n,
                            r.as_mut_ptr(),
                            n,
                            detail,
                        )
                    }
                } else {
                    let model = RmFrameTruss {
                        nodes: nodes.as_ptr(),
                        n_nodes: nodes.len(),
                        bars: bars.as_ptr(),
                        n_bars: bars.len(),
                        supports: supports.as_ptr(),
                        n_supports: supports.len(),
                        loads: loads.as_ptr(),
                        n_loads: loads.len(),
                    };
                    // SAFETY: model arrays live through the call; work, displacement, reaction, and detail do not overlap.
                    unsafe {
                        $select!(rm_frame_truss_solve, rm_frame_truss_solve_f32)(
                            &model,
                            w.as_mut_ptr(),
                            w.len(),
                            u.as_mut_ptr(),
                            n,
                            r.as_mut_ptr(),
                            n,
                            detail,
                        )
                    }
                };
                (code, [bits(&u), bits(&r)].concat())
            }
        }
    };
}
precision!(double, f64, select64);
precision!(single, f32, select32);
fn call(row: &(bool, &str, &str)) -> (i32, Vec<u64>, RmFrameErrorDetail) {
    if row.0 {
        single::call(row.1, row.2)
    } else {
        double::call(row.1, row.2)
    }
}
// Given both fixtures, when four threads replay three rotated rounds, then codes, bits and details match one thread.
#[test]
fn concurrent_replay() {
    let mut rows = Vec::new();
    for (single, text) in [
        (false, include_str!("../../tests/fixtures/values.tsv")),
        (true, include_str!("../../tests/fixtures/values_f32.tsv")),
    ] {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        assert_eq!(
            lines.next(),
            Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
        );
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 9);
            if [
                "truss_solve",
                "frame_solve",
                "fef_thermal",
                "released_local_stiffness",
            ]
            .contains(&fields[0])
            {
                rows.push((single, fields[0], fields[1]));
            }
        }
    }
    assert_eq!(rows.len(), 1732);
    let baseline: Vec<_> = rows.iter().map(call).collect();
    std::thread::scope(|scope| {
        for i in 0..4 {
            let (rows, baseline) = (&rows, &baseline);
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..rows.len() {
                        let j = (i * rows.len() / 4 + offset) % rows.len();
                        assert_eq!(
                            call(&rows[j]),
                            baseline[j],
                            "thread {i}, row {j}: {:?}",
                            rows[j]
                        );
                    }
                }
            });
        }
    });
}

}

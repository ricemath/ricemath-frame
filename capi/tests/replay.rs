//! Bit-for-bit C/core replay of both value fixtures, including caller-owned error details.
#[cfg(test)]
mod tests {
use core::ptr;
use ricemath_frame::{
    Bar, Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss, work_len,
};
use ricemath_frame_capi::*;
use std::collections::BTreeMap;

trait Bits {
    fn bits(&self) -> Vec<u64>;
}
impl Bits for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
impl Bits for f32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
impl<T: Bits, const N: usize> Bits for [T; N] {
    fn bits(&self) -> Vec<u64> {
        self.as_slice().bits()
    }
}
impl<T: Bits> Bits for [T] {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(Bits::bits).collect()
    }
}
fn int<T: Float>(v: T) -> usize {
    v.to_f64().to_string().parse().unwrap()
}
fn release<T: Float>(v: T) -> Release {
    [
        Release::Neither,
        Release::Start,
        Release::End,
        Release::Both,
    ][int(v)]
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
fn compare(
    expected: &Result<Vec<u64>, Error>,
    names: &[&str],
    marker: &[u64],
    want: &str,
    mut call: impl FnMut(*mut RmFrameErrorDetail) -> (i32, Vec<u64>),
) -> bool {
    let mut detail = dirty();
    let (code, bits) = call(&mut detail);
    let (expected_code, expected_detail) = expected.as_ref().err().map_or_else(
        || {
            (
                0,
                RmFrameErrorDetail {
                    code: 0,
                    set: 0,
                    expected: 0,
                    found: 0,
                    index: 0,
                    expected_value: 0.0,
                    found_value: 0.0,
                    field: [0; 32],
                    reason: [0; 128],
                },
            )
        },
        |e| (error_code(e, names), fault_of(e, names).detail()),
    );
    let fixture_code = if let Some(name) = want.strip_prefix("InvalidInput:") {
        let name = if [
            "nodes",
            "bars",
            "members",
            "supports",
            "loads",
            "member_loads",
        ]
        .contains(&name)
        {
            "model"
        } else {
            name
        };
        1 + 256
            * i32::try_from(names.iter().position(|&n| n == name).unwrap())
                .unwrap()
                .checked_add(1)
                .unwrap()
    } else {
        match want {
            "-" => 0,
            "Unstable" => 2,
            "NoValue" => 3,
            _ => panic!("unknown error {want}"),
        }
    };
    let mut ok = code == expected_code
        && code == fixture_code
        && detail == expected_detail
        && detail.expected_value.to_bits() == expected_detail.expected_value.to_bits()
        && detail.found_value.to_bits() == expected_detail.found_value.to_bits()
        && bits == *expected.as_ref().unwrap_or(&marker.to_vec());
    if expected.is_err() {
        let (again, output) = call(ptr::null_mut());
        ok &= again == code && output == marker;
    }
    ok
}

#[derive(Debug)]
struct Data<T> {
    nodes: Vec<[T; 2]>,
    bars: Vec<Bar<T>>,
    members: Vec<Member<T>>,
    supports: Vec<Support<T>>,
    loads: Vec<NodalLoad<T>>,
    member_loads: Vec<MemberLoad<T>>,
}
fn decode<T: Float>(a: &[T], frame: bool) -> Data<T> {
    let widths: &[usize] = if frame {
        &[2, 6, 7, 4, 7]
    } else {
        &[2, 4, 5, 3]
    };
    let mut pos = 2 + widths.len();
    let groups: Vec<_> = widths
        .iter()
        .enumerate()
        .map(|(k, w)| {
            let n = int(a[2 + k]) * w;
            let g = &a[pos..pos + n];
            pos += n;
            g
        })
        .collect();
    let mut d = Data {
        nodes: groups[0].chunks_exact(2).map(|p| [p[0], p[1]]).collect(),
        bars: Vec::new(),
        members: Vec::new(),
        supports: Vec::new(),
        loads: Vec::new(),
        member_loads: Vec::new(),
    };
    if frame {
        d.members = groups[1]
            .chunks_exact(6)
            .map(|m| Member {
                start: int(m[0]),
                end: int(m[1]),
                e: m[2],
                area: m[3],
                inertia: m[4],
                release: release(m[5]),
            })
            .collect();
        d.member_loads = groups[4]
            .chunks_exact(7)
            .map(|m| MemberLoad {
                member: int(m[0]),
                fef: m[1..7].try_into().unwrap(),
            })
            .collect();
    } else {
        d.bars = groups[1]
            .chunks_exact(4)
            .map(|b| Bar {
                start: int(b[0]),
                end: int(b[1]),
                e: b[2],
                area: b[3],
            })
            .collect();
    }
    d.supports = groups[2]
        .chunks_exact(if frame { 7 } else { 5 })
        .map(|s| Support {
            node: int(s[0]),
            fix: [int(s[1]) != 0, int(s[2]) != 0, frame && int(s[3]) != 0],
            spring: if frame {
                [s[4], s[5], s[6]]
            } else {
                [s[3], s[4], T::ZERO]
            },
        })
        .collect();
    d.loads = groups[3]
        .chunks_exact(if frame { 4 } else { 3 })
        .map(|l| NodalLoad {
            node: int(l[0]),
            force: [l[1], l[2], if frame { l[3] } else { T::ZERO }],
        })
        .collect();
    assert_eq!(pos, a.len());
    d
}
macro_rules! read_arg {
    (s, $it:ident) => {
        *$it.next().unwrap()
    };
    (p, $it:ident) => {
        core::array::from_fn::<_, 2, _>(|_| *$it.next().unwrap())
    };
    (v, $it:ident) => {
        core::array::from_fn::<_, 6, _>(|_| *$it.next().unwrap())
    };
    (r, $it:ident) => {
        *$it.next().unwrap()
    };
}
macro_rules! core_arg {
    (r, $v:ident) => {
        release($v)
    };
    ($kind:ident, $v:ident) => {
        $v
    };
}
macro_rules! c_arg {
    (r, $v:ident) => {
        i32::try_from(int($v)).unwrap()
    };
    (p, $v:ident) => {
        &$v
    };
    (v, $v:ident) => {
        &$v
    };
    (s, $v:ident) => {
        $v
    };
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
    ($module:ident, $t:ty, $select:ident, $file:literal, $total:literal, $errors:literal, $column:literal, $d:tt) => {
        mod $module {
            use super::*;
            type T = $t;
            fn small(name: &str, a: &[T], want: &str) -> bool {
                let reordered;
                let a = if name == "released_fixed_end" { reordered = [&a[..2], &a[3..], &a[2..3]].concat(); &reordered } else {a};
                macro_rules! case {
                    ($dcore:path, $dc64:ident, $dc32:ident, $dshape:expr, $d($darg:ident:$dkind:ident),+) => {
                        if name == stringify!($dc64).strip_prefix("rm_frame_").unwrap() {
                            let mut it = a[1..].iter();
                            $d(let $darg = read_arg!($dkind, it);)+
                            assert!(it.next().is_none());
                            let expected = $dcore($d(core_arg!($dkind, $darg)),+).map(|v| v.bits());
                            let marker = $dshape;
                            return compare(&expected, &[$d(stringify!($darg),)+ "out"], &marker.bits(), want, |detail| {
                                let mut out = marker;
                                // SAFETY: inputs and output are live, aligned, disjoint arrays; detail is separate or null.
                                let code = unsafe { $select!($dc64, $dc32)($d(c_arg!($dkind, $darg),)+ &mut out, detail) };
                                (code, out.bits())
                            });
                        }
                    };
                }
                case!(ricemath_frame::element::frame_local_stiffness, rm_frame_frame_local_stiffness, rm_frame_frame_local_stiffness_f32, [[T::from_f64(91.0);6];6], e:s, a:s, i:s, l:s);
                case!(ricemath_frame::element::frame_global_stiffness, rm_frame_frame_global_stiffness, rm_frame_frame_global_stiffness_f32, [[T::from_f64(91.0);6];6], e:s, a:s, i:s, start:p, end:p);
                case!(ricemath_frame::element::truss_global_stiffness, rm_frame_truss_global_stiffness, rm_frame_truss_global_stiffness_f32, [[T::from_f64(91.0);4];4], e:s, a:s, start:p, end:p);
                case!(ricemath_frame::release::released_local_stiffness, rm_frame_released_local_stiffness, rm_frame_released_local_stiffness_f32, [[T::from_f64(91.0);6];6], e:s, a:s, i:s, l:s, release:r);
                case!(ricemath_frame::release::released_fixed_end, rm_frame_released_fixed_end, rm_frame_released_fixed_end_f32, [T::from_f64(91.0);6], l:s, fef:v, release:r);
                case!(ricemath_frame::fixed_end::fef_uniform, rm_frame_fef_uniform, rm_frame_fef_uniform_f32, [T::from_f64(91.0);6], w:s, l:s);
                case!(ricemath_frame::fixed_end::fef_partial_uniform, rm_frame_fef_partial_uniform, rm_frame_fef_partial_uniform_f32, [T::from_f64(91.0);6], w:s, a:s, b:s, l:s);
                case!(ricemath_frame::fixed_end::fef_point, rm_frame_fef_point, rm_frame_fef_point_f32, [T::from_f64(91.0);6], p:s, a:s, l:s);
                case!(ricemath_frame::fixed_end::fef_couple, rm_frame_fef_couple, rm_frame_fef_couple_f32, [T::from_f64(91.0);6], m:s, a:s, l:s);
                case!(ricemath_frame::varying::fef_linear, rm_frame_fef_linear, rm_frame_fef_linear_f32, [T::from_f64(91.0);6], w1:s, w2:s, a:s, b:s, l:s);
                case!(ricemath_frame::varying::fef_axial_uniform, rm_frame_fef_axial_uniform, rm_frame_fef_axial_uniform_f32, [T::from_f64(91.0);6], n:s, l:s);
                case!(ricemath_frame::varying::fef_axial_point, rm_frame_fef_axial_point, rm_frame_fef_axial_point_f32, [T::from_f64(91.0);6], p:s, a:s, l:s);
                case!(ricemath_frame::thermal::fef_thermal, rm_frame_fef_thermal, rm_frame_fef_thermal_f32, [T::from_f64(91.0);6], e:s, a:s, i:s, alpha:s, dt:s, dt_grad:s, depth:s);
                case!(ricemath_frame::projection::local_load, rm_frame_local_load, rm_frame_local_load_f32, [T::from_f64(91.0);2], qx:s, qy:s, start:p, end:p);
                case!(ricemath_frame::projection::projected_load, rm_frame_projected_load, rm_frame_projected_load_f32, [T::from_f64(91.0);2], qy:s, start:p, end:p);
                case!(ricemath_frame::diagram::section_forces, rm_frame_section_forces, rm_frame_section_forces_f32, [T::from_f64(91.0);3], q:v, w:s, n:s, l:s, x:s);
                case!(ricemath_frame::diagram::section_deflection, rm_frame_section_deflection, rm_frame_section_deflection_f32, [T::from_f64(91.0);2], d:v, e:s, i:s, w:s, l:s, x:s);
                panic!("unknown function {name}")
            }
            fn model(name: &str, a: &[T], want: &str) -> bool {
                let is_frame = name == "frame_solve" || name == "member_end_forces";
                let d = decode(a, is_frame);
                let bars: Vec<_> = d.bars.iter().map(|b| RmFrameBar { start:b.start, end:b.end, e:b.e, area:b.area }).collect();
                let members: Vec<_> = d.members.iter().map(|m| RmFrameMember { start:m.start, end:m.end, e:m.e, area:m.area, inertia:m.inertia, release: match m.release { Release::Neither=>0, Release::Start=>1, Release::End=>2, Release::Both=>3 } }).collect();
                let supports: Vec<_> = d.supports.iter().map(|s| RmFrameSupport { node:s.node, fix:s.fix.map(i32::from), spring:s.spring }).collect();
                let loads: Vec<_> = d.loads.iter().map(|l| RmFrameNodalLoad { node:l.node, force:l.force }).collect();
                let member_loads: Vec<_> = d.member_loads.iter().map(|l| RmFrameMemberLoad { member:l.member, fef:l.fef }).collect();
                let ct = RmFrameTruss { nodes:d.nodes.as_ptr(), n_nodes:d.nodes.len(), bars:bars.as_ptr(), n_bars:bars.len(), supports:supports.as_ptr(), n_supports:supports.len(), loads:loads.as_ptr(), n_loads:loads.len() };
                let cf = RmFrameFrame { nodes:d.nodes.as_ptr(), n_nodes:d.nodes.len(), members:members.as_ptr(), n_members:members.len(), supports:supports.as_ptr(), n_supports:supports.len(), loads:loads.as_ptr(), n_loads:loads.len(), member_loads:member_loads.as_ptr(), n_member_loads:member_loads.len() };
                let t = Truss { nodes:&d.nodes, bars:&d.bars, supports:&d.supports, loads:&d.loads };
                let f = Frame { nodes:&d.nodes, members:&d.members, supports:&d.supports, loads:&d.loads, member_loads:&d.member_loads };
                let n = d.nodes.len() * if is_frame {3} else {2};
                let (mut w, mut u, mut r) = (vec![T::from_f64(91.0);work_len(n)], vec![T::from_f64(91.0);n], vec![T::from_f64(91.0);n]);
                let solved = if is_frame { ricemath_frame::frame::frame_solve(&f, &mut w, &mut u, &mut r) } else { ricemath_frame::truss::truss_solve(&t, &mut w, &mut u, &mut r) };
                let expected = solved.map(|()| [u.bits(), r.bits()].concat());
                let mut cu = vec![T::from_f64(91.0);n];
                let solve_want = if expected.is_err() || name.ends_with("solve") {want} else {"-"};
                let mut ok = compare(&expected, &["model","work","work_len","disp","disp_len","react","react_len"], &vec![T::from_f64(91.0);2*n].bits(), solve_want, |detail| {
                    let (mut cw, mut cr) = (vec![T::from_f64(91.0);work_len(n)], vec![T::from_f64(91.0);n]); cu.fill(T::from_f64(91.0));
                    // SAFETY: all model arrays remain live; work, outputs, and detail are separate valid buffers.
                    let code = unsafe { if is_frame { $select!(rm_frame_frame_solve, rm_frame_frame_solve_f32)(&cf,cw.as_mut_ptr(),cw.len(),cu.as_mut_ptr(),n,cr.as_mut_ptr(),n,detail) } else { $select!(rm_frame_truss_solve, rm_frame_truss_solve_f32)(&ct,cw.as_mut_ptr(),cw.len(),cu.as_mut_ptr(),n,cr.as_mut_ptr(),n,detail) } };
                    (code, [cu.bits(), cr.bits()].concat())
                });
                if expected.is_err() || name.ends_with("solve") { return ok; }
                macro_rules! forces {
                    ($dcore:path, $dc64:ident, $dc32:ident, $dmodel:ident, $dcmodel:ident, $dmarker:expr) => {{
                        let mut out = $dmarker;
                        let expected = $dcore(&$dmodel, &u, &mut out).map(|()| out.bits());
                        ok &= compare(&expected, &["model","disp","disp_len","out","out_len"], &$dmarker.bits(), want, |detail| {
                            let mut out = $dmarker;
                            // SAFETY: model and displacement are readable; output and detail are separate writable buffers.
                            let code = unsafe { $select!($dc64,$dc32)(&$dcmodel,cu.as_ptr(),n,out.as_mut_ptr(),out.len(),detail) };
                            (code,out.bits())
                        });
                    }};
                }
                if is_frame { forces!(ricemath_frame::frame::member_end_forces,rm_frame_member_end_forces,rm_frame_member_end_forces_f32,f,cf,vec![[T::from_f64(91.0);6];members.len()]); }
                else { forces!(ricemath_frame::truss::bar_forces,rm_frame_bar_forces,rm_frame_bar_forces_f32,t,ct,vec![T::from_f64(91.0);bars.len()]); }
                ok
            }
            #[test]
            fn replay() {
                let mut lines = include_str!($file).lines().filter(|l| !l.starts_with('#'));
                assert_eq!(lines.next(),Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup"));
                let (mut counts, mut errors, mut failures) = (BTreeMap::new(),0,Vec::new());
                for line in lines {
                    let fields: Vec<_> = line.split('\t').collect(); assert_eq!(fields.len(),9);
                    let (name,args,want) = (fields[0],fields[1],fields[2]);
                    *counts.entry(name).or_insert(0) += 1; errors += usize::from(want != "-");
                    let a: Vec<T> = args.split(',').map(|v| T::from_f64(v.parse::<f64>().unwrap())).collect();
                    let ok = if ["truss_solve","bar_forces","frame_solve","member_end_forces"].contains(&name) {model(name,&a,want)} else {small(name,&a,want)};
                    if !ok { failures.push(format!("{} {name} {args}",$file)); }
                }
                println!("{}: {} replayed rows ({errors} errors): {counts:?}",$file,counts.values().sum::<usize>());
                assert_eq!(counts.values().sum::<usize>(),$total); assert_eq!(errors,$errors);
                let expected = [("frame_local_stiffness",366,331),("frame_global_stiffness",436,401),("truss_global_stiffness",132,132),("released_local_stiffness",578,578),("released_fixed_end",122,122),("fef_uniform",32,27),("fef_partial_uniform",39,39),("fef_point",44,44),("fef_couple",31,31),("fef_linear",38,38),("fef_axial_uniform",19,19),("fef_axial_point",43,43),("fef_thermal",26,26),("local_load",9,9),("projected_load",11,11),("section_forces",63,63),("section_deflection",38,38),("truss_solve",114,98),("bar_forces",38,33),("frame_solve",156,156),("member_end_forces",114,114)];
                assert_eq!(counts.len(),expected.len()); for (name,a,b) in expected { assert_eq!(counts[name],if $column == 0 {a} else {b},"{name}"); }
                assert!(failures.is_empty(),"{} differences:\n{}",failures.len(),failures.into_iter().take(20).collect::<Vec<_>>().join("\n"));
            }
        }
    };
}
precision!(double, f64, select64, "../../tests/fixtures/values.tsv", 2449, 63, 0, $);
precision!(single, f32, select32, "../../tests/fixtures/values_f32.tsv", 2353, 66, 1, $);

}

//! Shared text of the plain-API pin: the public signatures, the C header lines and the result bits.
//! The pin test reads the data file; the generator test writes it. Nothing here is a fixture value:
//! the results are produced by the crate itself and pinned to detect a later change.

use core::fmt::Write as _;
use ricemath_frame::element::frame_local_geometric_stiffness;
use ricemath_frame::frame3d::amplify_p_delta_af;
use ricemath_frame::inclined::inclined_rotation;
use ricemath_frame::{
    Error, Float, fef_axial_point, fef_axial_uniform, fef_couple, fef_linear, fef_partial_uniform,
    fef_point, fef_thermal, fef_uniform, frame_global_stiffness, frame_local_stiffness, local_load,
    projected_load, section_forces, truss_global_stiffness,
};
mod scan;
pub(crate) use scan::{root, rust_signatures};

/// Hex bits of one float.
pub(crate) trait Bits: Float {
    /// The bits as lower-case hex text.
    fn hex(self) -> String;
    /// The type name.
    fn name() -> &'static str;
}
impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
    fn name() -> &'static str {
        "f64"
    }
}
impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
    fn name() -> &'static str {
        "f32"
    }
}

/// One line per function declaration of the C header: `H<TAB>line`.
pub(crate) fn header_functions() -> Vec<String> {
    let text = std::fs::read_to_string(root().join("capi/include/ricemath_frame.h")).unwrap();
    text.lines()
        .filter(|l| {
            !l.starts_with("typedef") && l.contains(" rm_frame_") || l.contains(" *rm_frame_")
        })
        .filter(|l| l.ends_with(");") && !l.starts_with("typedef"))
        .map(|l| format!("H\t{}", l.trim()))
        .collect()
}

type Row<T> = (&'static str, usize, Result<Vec<T>, Error>);

fn flat<T: Float, const N: usize>(r: Result<[T; N], Error>) -> Result<Vec<T>, Error> {
    r.map(|a| a.to_vec())
}

fn flat2<T: Float, const N: usize, const M: usize>(
    r: Result<[[T; N]; M], Error>,
) -> Result<Vec<T>, Error> {
    r.map(|a| a.iter().flat_map(|row| row.iter().copied()).collect())
}

const L3: [f64; 3] = [5.0, 2.5, 12.0];
const A3: [f64; 3] = [1.5, 0.75, 4.0];
const S3: [f64; 3] = [10.0, -3.5, 7.25];
const KF: [f64; 3] = [0.0, 1.0, 2.0];
const ENDS: [([f64; 2], [f64; 2]); 3] = [
    ([0.0, 0.0], [4.0, 3.0]),
    ([1.0, -2.0], [7.5, 2.5]),
    ([-3.0, 1.0], [2.0, 9.0]),
];

fn rows<T: Bits>() -> Vec<Row<T>> {
    let c = T::from_f64;
    let mut v: Vec<Row<T>> = Vec::new();
    // Three or more normal points for each function; the values are inputs, not fixtures.
    let (l3, a3, s3) = (L3, A3, S3);
    for k in 0..3 {
        let (w, a, l) = (c(s3[k]), c(a3[k]), c(l3[k]));
        let b = c(a3[k] + 1.25);
        v.push(("fef_uniform", k, flat(fef_uniform(w, l))));
        v.push((
            "fef_partial_uniform",
            k,
            flat(fef_partial_uniform(w, a, b, l)),
        ));
        v.push(("fef_point", k, flat(fef_point(w, a, l))));
        v.push(("fef_couple", k, flat(fef_couple(w, a, l))));
        v.push((
            "fef_linear",
            k,
            flat(fef_linear(w, c(s3[k] * 0.5 + 1.0), a, b, l)),
        ));
        v.push(("fef_axial_uniform", k, flat(fef_axial_uniform(w, l))));
        v.push(("fef_axial_point", k, flat(fef_axial_point(w, a, l))));
    }
    member_rows(&mut v);
    v
}

fn member_rows<T: Bits>(v: &mut Vec<Row<T>>) {
    let c = T::from_f64;
    for k in 0..3 {
        let (w, l) = (c(S3[k]), c(L3[k]));
        let (e, area, i) = (
            c(200.0 + 10.0 * KF[k]),
            c(0.5 + 0.25 * KF[k]),
            c(0.125 + 0.0625 * KF[k]),
        );
        v.push((
            "fef_thermal",
            k,
            flat(fef_thermal(
                e,
                area,
                i,
                c(0.0125),
                c(20.0 + KF[k]),
                c(5.0),
                c(0.5),
            )),
        ));
        v.push((
            "frame_local_stiffness",
            k,
            flat2(frame_local_stiffness(e, area, i, l)),
        ));
        v.push((
            "frame_local_geometric_stiffness",
            k,
            flat2(frame_local_geometric_stiffness(w, l)),
        ));
        let (s, t) = ENDS[k];
        let (s, t) = ([c(s[0]), c(s[1])], [c(t[0]), c(t[1])]);
        v.push((
            "frame_global_stiffness",
            k,
            flat2(frame_global_stiffness(e, area, i, s, t)),
        ));
        v.push((
            "truss_global_stiffness",
            k,
            flat2(truss_global_stiffness(e, area, s, t)),
        ));
        v.push((
            "local_load",
            k,
            flat(local_load(w, c(S3[(k + 1) % 3]), s, t)),
        ));
        v.push(("projected_load", k, flat(projected_load(w, s, t))));
        let (cs, sn) = ([0.6, 0.28, -0.8][k], [0.8, 0.96, 0.6][k]);
        v.push((
            "inclined_rotation",
            k,
            flat2(inclined_rotation(c(cs), c(sn))),
        ));
        v.push((
            "amplify_p_delta_af",
            k,
            amplify_p_delta_af(w, c(2.0), c(100.0 + KF[k])).map(|x| vec![x]),
        ));
        let q = [c(1.0), c(2.0 + KF[k]), c(-3.0), c(-1.0), c(4.0), c(5.0)];
        v.push((
            "section_forces",
            k,
            flat(section_forces(q, w, c(0.5), l, c(1.25))),
        ));
    }
}

/// One line per function and point and type: `R<TAB>name<TAB>type<TAB>point<TAB>bits`.
pub(crate) fn result_lines() -> Vec<String> {
    let mut out = Vec::new();
    out.extend(lines_for::<f64>());
    out.extend(lines_for::<f32>());
    out
}

fn lines_for<T: Bits>() -> Vec<String> {
    rows::<T>()
        .into_iter()
        .map(|(name, k, r)| {
            let mut s = format!("R\t{name}\t{}\t{k}\t", T::name());
            match r {
                Ok(vals) => {
                    let hex: Vec<String> = vals.into_iter().map(Bits::hex).collect();
                    s.push_str(&hex.join(","));
                }
                Err(e) => {
                    let _ = write!(s, "err:{e:?}");
                }
            }
            s
        })
        .collect()
}

/// All pinned lines, in file order.
pub(crate) fn current_lines() -> Vec<String> {
    let mut v = rust_signatures();
    v.extend(header_functions());
    v.extend(result_lines());
    v
}

/// The function name of a pinned line, for a failure message.
pub(crate) fn function_name(line: &str) -> String {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields[0] {
        "R" => fields[1].to_string(),
        "S" => {
            let sig = fields[2];
            let after = sig.split("fn ").nth(1).unwrap_or(sig);
            let end = after.find(['<', '(']).unwrap_or(after.len());
            format!("{} ({})", &after[..end], fields[1])
        }
        _ => {
            let at = fields[1].find("rm_frame_").unwrap_or(0);
            let tail = &fields[1][at..];
            tail[..tail.find('(').unwrap_or(tail.len())].to_string()
        }
    }
}

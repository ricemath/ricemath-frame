//! Native bit records for replay through language wrappers; no oracle code is called.
use ricemath_frame::Float;
use ricemath_frame_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Res<T> = Result<T, Box<dyn core::error::Error>>;
fn numbers(s: &str) -> Res<Vec<f64>> {
    s.split([',', ' '])
        .filter(|v| !v.is_empty())
        .map(|v| Ok(v.parse()?))
        .collect()
}
fn at(a: &[f64], i: usize) -> Res<f64> {
    a.get(i).copied().ok_or_else(|| "missing argument".into())
}
fn count(v: f64) -> Res<usize> {
    Ok(v.to_string().parse()?)
}
fn part(a: &[f64], start: usize, n: usize) -> Res<&[f64]> {
    a.get(start..start + n).ok_or_else(|| "short record".into())
}
fn hex(a: &[f64]) -> String {
    if a.is_empty() {
        return "-".into();
    }
    a.iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn emit<T: Float>(
    w: &mut impl Write,
    f: usize,
    id: &str,
    args: &[f64],
    error: &str,
) -> Res<Vec<f64>> {
    let mut out = Vec::new();
    let (status, field) = match call::<T>(u32::try_from(f)?, args, &mut out) {
        Ok(()) => {
            if error != "-" {
                return Err(format!("{id}: expected {error}").into());
            }
            (0, String::from("-"))
        }
        Err(Fault::BadCall(reason)) => return Err(format!("{id}: BadCall {reason}").into()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let field = d
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| u8::try_from(*v))
                .collect::<Result<Vec<_>, _>>()?;
            let field = String::from_utf8(field)?;
            let valid = match error {
                "NoValue" => d.code & 255 == 3,
                "Unstable" => d.code & 255 == 2,
                "-" => false,
                other => {
                    d.code & 255 == 1
                        && field == other.strip_prefix("InvalidInput:").unwrap_or(other)
                }
            };
            if !valid {
                return Err(format!("{id}: expected {error}, got {} {field}", d.code).into());
            }
            out.clear();
            (d.code, if field.is_empty() { "-".into() } else { field })
        }
    };
    let ty = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    writeln!(
        w,
        "R\t{ty}\t{f}\t{id}\t{}\t{}\t{status}\t{field}",
        hex(args),
        hex(&out)
    )?;
    Ok(out)
}
// Convert the fixture model record to the ABI, expanding the truss support and load rows.
fn model(a: &[f64], truss: bool) -> Res<(Vec<f64>, usize)> {
    let n: Vec<usize> = part(a, 2, if truss { 4 } else { 5 })?
        .iter()
        .map(|v| count(*v))
        .collect::<Res<_>>()?;
    let mut out = part(a, 2, n.len())?.to_vec();
    let mut pos = 2 + n.len();
    let widths: &[usize] = if truss {
        &[2, 4, 5, 3]
    } else {
        &[2, 6, 7, 4, 7]
    };
    for (group, (&rows, &width)) in n.iter().zip(widths).enumerate() {
        for row in part(a, pos, rows * width)?.chunks_exact(width) {
            if truss && group == 2 {
                out.extend_from_slice(part(row, 0, 3)?);
                out.push(0.0);
                out.extend_from_slice(part(row, 3, 2)?);
                out.push(0.0);
            } else {
                out.extend_from_slice(row);
                if truss && group == 3 {
                    out.push(0.0);
                }
            }
        }
        pos += rows * width;
    }
    Ok((out, pos))
}
fn imposed_row<T: Float>(
    w: &mut impl Write,
    f: usize,
    id: &str,
    groups: &[Vec<f64>],
    error: &str,
) -> Res<()> {
    let a = groups.first().ok_or("no arguments")?;
    let (mut m, _) = model(a, true)?;
    let nodes = count(at(a, 2)?)?;
    let dofs = 2 * nodes;
    let mut expected = error;
    let mut strain = groups.get(1).ok_or("no strain")?.clone();
    let mut p = groups.get(2).ok_or("no prescribed")?.clone();
    let support = 4 + 2 * nodes + 4 * count(at(a, 3)?)?;
    match error {
        "strain" => strain.clear(),
        "prescribed" => *p.first_mut().ok_or("empty prescribed")? = f64::INFINITY,
        "nonfixed" => {
            *m.get_mut(support + 1).ok_or("no support")? = 0.0;
            expected = "prescribed";
        }
        "Unstable" => {
            let ns = count(at(a, 4)?)?;
            m.drain(support..support + 7 * ns);
            *m.get_mut(2).ok_or("no support count")? = 0.0;
            p.fill(0.0);
        }
        _ => {}
    }
    m.push(f64::from(u32::try_from(strain.len())?));
    m.extend(strain);
    let solve_args = [m.clone(), p].concat();
    if f == 42 && error == "-" {
        let mut u = Vec::new();
        call::<T>(41, &solve_args, &mut u).map_err(|e| format!("{id}: {e:?}"))?;
        m.extend_from_slice(part(&u, 0, dofs)?);
        emit::<T>(w, 42, id, &m, "-")?;
    } else {
        emit::<T>(w, 41, id, &solve_args, expected)?;
    }
    Ok(())
}
fn rows<T: Float>(w: &mut impl Write, text: &str, source: &str, total: &mut usize) -> Res<()> {
    let lines: Vec<_> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t") && !l.is_empty())
        .collect();
    for (i, line) in lines.iter().enumerate() {
        let c: Vec<_> = line.split('\t').collect();
        let col = |n| c.get(n).copied().ok_or("missing column");
        let name = col(0)?;
        let f = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .ok_or("unknown fixture function")?;
        let imposed = f == 41 || f == 42;
        let error = col(if imposed { 3 } else { 2 })?;
        let raw = if imposed && error != "-" {
            lines
                .first()
                .and_then(|s| s.split('\t').nth(2))
                .ok_or("no baseline")?
        } else {
            col(if imposed { 2 } else { 1 })?
        };
        let groups: Vec<_> = raw.split(';').map(numbers).collect::<Res<_>>()?;
        let a = groups.first().ok_or("no arguments")?;
        let mut args;
        let mut function = f;
        let expected = error;
        let id = format!("{source}:{}", i + 1);
        if matches!(f, 21..=24 | 33..=35 | 41 | 42) {
            let truss = matches!(f, 21 | 22 | 41 | 42);
            let (mut m, end) = model(a, truss)?;
            let nodes = count(at(a, 2)?)?;
            let dofs = nodes * if truss { 2 } else { 3 };
            if imposed {
                imposed_row::<T>(w, f, &id, &groups, error)?;
                *total += 1;
                continue;
            }
            if f == 34 {
                m.extend([
                    200.0,
                    if T::MANTISSA_DIGITS == 24 {
                        1e-5
                    } else {
                        1e-12
                    },
                ]);
            } else if f == 35 {
                m.extend(groups.get(1).ok_or("no prescribed")?);
            } else if f == 33 {
                m.extend(a.get(end..).ok_or("no axial")?);
            }
            if f == 22 || f == 24 {
                let solve = if truss { 21 } else { 23 };
                let mut u = Vec::new();
                match call::<T>(solve, &m, &mut u) {
                    Ok(()) => m.extend_from_slice(part(&u, 0, dofs)?),
                    Err(Fault::Core(_)) => {
                        function = usize::try_from(solve)?;
                    }
                    Err(Fault::BadCall(reason)) => {
                        return Err(format!("{id}: BadCall {reason}").into());
                    }
                }
            }
            args = m;
        } else {
            args = a.get(1..).ok_or("missing entry")?.to_vec();
            if f == 4 {
                let r = args.remove(1);
                args.push(r);
            }
        }
        emit::<T>(w, function, &id, &args, expected)?;
        *total += 1;
    }
    Ok(())
}
#[rustfmt::skip]
fn run() -> Res<()> {
    let w = &mut io::BufWriter::new(io::stdout().lock());
    let mut total = 0;
    macro_rules! pair {
        ($base:literal, $single:literal) => {
            rows::<f64>(w, include_str!($base), $base, &mut total)?;
            rows::<f32>(w, include_str!($single), $single, &mut total)?;
        };
    }
    pair!("../../tests/fixtures/values.tsv", "../../tests/fixtures/values_f32.tsv");
    pair!("../../tests/data/diagram_deflection.tsv", "../../tests/data/diagram_deflection_f32.tsv");
    pair!("../../tests/data/diagram_loads.tsv", "../../tests/data/diagram_loads_f32.tsv");
    pair!("../../tests/data/geometric.tsv", "../../tests/data/geometric_f32.tsv");
    pair!("../../tests/data/p_delta.tsv", "../../tests/data/p_delta_f32.tsv");
    pair!("../../tests/data/frame_prescribed.tsv", "../../tests/data/frame_prescribed_f32.tsv");
    pair!("../../tests/data/timoshenko.tsv", "../../tests/data/timoshenko_f32.tsv");
    pair!("../../tests/data/semi_rigid.tsv", "../../tests/data/semi_rigid_f32.tsv");
    pair!("../../tests/data/truss_imposed.tsv", "../../tests/data/truss_imposed_f32.tsv");
    for (f, args) in [
        (17, vec![4.0, 2.0, 0.0, 0.0, 3.0, 4.0, 9.0]),
        (18, vec![6.0]),
        (36, vec![0.0, 0.0, 0.0]),
    ] {
        emit::<f64>(w, f, "probe", &args, "-")?;
        emit::<f32>(w, f, "probe", &args, "-")?;
        total += 2;
    }
    writeln!(w, "END {total}")?;
    Ok(())
}
fn main() -> Res<()> {
    run()
}

//! Writes the validation report (JSON) of the fixture replay to the path of the first argument.
//!
//! Each entry holds the counts and the worst route O error, in units of `eps * scale + tiny`,
//! of one function and one type. The replay helper panics on a failed row, so a written report
//! means that every row passed.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use std::{env, fs, io};

use ricemath_frame::{
    Error, Float, Frame, bar_forces, fef_axial_point, fef_axial_uniform, fef_couple, fef_linear,
    fef_partial_uniform, fef_point, fef_thermal, fef_uniform, frame_global_stiffness,
    frame_local_stiffness, frame_solve, local_load, member_end_forces, projected_load,
    released_fixed_end, released_local_stiffness, section_deflection, section_forces,
    truss_global_stiffness, truss_solve, work_len,
};

/// The disp and react vectors of a solved model.
type Solution<T> = (Vec<T>, Vec<T>);

fn solve_frame<T: Float>(f: &Frame<'_, T>) -> Result<Solution<T>, Error> {
    let n = f.dofs();
    let mut w = vec![T::ZERO; work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    frame_solve(f, &mut w, &mut u, &mut r)?;
    Ok((u, r))
}

fn frame_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let (u, r) = solve_frame(&d.frame())?;
    Ok(common::pick(&d, &u, &r))
}

fn member_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let f = d.frame();
    let (u, _) = solve_frame(&f)?;
    let mut out = vec![[T::ZERO; 6]; f.members.len()];
    member_end_forces(&f, &u, &mut out)?;
    // An index outside the result is a bad fixture row: NaN fails the replay.
    let value = out.get(d.index / 6).and_then(|m| m.get(d.index % 6));
    Ok(value.copied().unwrap_or(T::from_f64(f64::NAN)))
}

fn truss_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::truss(a);
    let t = d.truss();
    let n = t.dofs();
    let mut w = vec![T::ZERO; work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    truss_solve(&t, &mut w, &mut u, &mut r).map(|()| common::pick(&d, &u, &r))
}

fn bar_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::truss(a);
    let t = d.truss();
    let n = t.dofs();
    let mut w = vec![T::ZERO; work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    truss_solve(&t, &mut w, &mut u, &mut r)?;
    let mut out = vec![T::ZERO; t.bars.len()];
    bar_forces(&t, &u, &mut out)?;
    Ok(out.get(d.index).copied().unwrap_or(T::from_f64(f64::NAN)))
}

/// The report lines of one function: f64, then f32.
macro_rules! entry {
    ($lines:ident, $name:literal, $f:expr) => {
        $lines.push(line($name, "f64", common::replay::<f64, _>($name, $f)));
        $lines.push(line($name, "f32", common::replay::<f32, _>($name, $f)));
    };
}

fn line(name: &str, kind: &str, report: common::Report) -> String {
    let (rows, error_rows, x_rows) = report.counts();
    let mut out = String::new();
    // Writing into a `String` cannot fail.
    let _ = write!(
        out,
        "{{\"function\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {:.3e}}}",
        report.worst
    );
    out
}

/// The entries of `diagram`, `element` and `fixed_end`.
fn member_functions(lines: &mut Vec<String>) {
    entry!(lines, "section_forces", |a| {
        let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10] = common::args(a);
        section_forces([a1, a2, a3, a4, a5, a6], a7, a8, a9, a10).map(|v| common::at(v, a0))
    });
    entry!(lines, "section_deflection", |a| {
        let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11] = common::args(a);
        section_deflection([a1, a2, a3, a4, a5, a6], a7, a8, a9, a10, a11)
            .map(|v| common::at(v, a0))
    });
    entry!(lines, "frame_local_stiffness", |a| {
        let [a0, a1, a2, a3, a4] = common::args(a);
        frame_local_stiffness(a1, a2, a3, a4).map(|k| common::at2(k, a0))
    });
    entry!(lines, "frame_global_stiffness", |a| {
        let [a0, a1, a2, a3, a4, a5, a6, a7] = common::args(a);
        frame_global_stiffness(a1, a2, a3, [a4, a5], [a6, a7]).map(|k| common::at2(k, a0))
    });
    entry!(lines, "truss_global_stiffness", |a| {
        let [a0, a1, a2, a3, a4, a5, a6] = common::args(a);
        truss_global_stiffness(a1, a2, [a3, a4], [a5, a6]).map(|k| common::at2(k, a0))
    });
    entry!(lines, "fef_uniform", |a| {
        let [a0, a1, a2] = common::args(a);
        fef_uniform(a1, a2).map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_partial_uniform", |a| {
        let [a0, a1, a2, a3, a4] = common::args(a);
        fef_partial_uniform(a1, a2, a3, a4).map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_point", |a| {
        let [a0, a1, a2, a3] = common::args(a);
        fef_point(a1, a2, a3).map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_couple", |a| {
        let [a0, a1, a2, a3] = common::args(a);
        fef_couple(a1, a2, a3).map(|v| common::at(v, a0))
    });
}

/// The entries of `frame`, `projection`, `release`, `thermal`, `truss` and `varying`.
fn other_functions(lines: &mut Vec<String>) {
    entry!(lines, "frame_solve", frame_row);
    entry!(lines, "member_end_forces", member_row);
    entry!(lines, "local_load", |a| {
        let [a0, a1, a2, a3, a4, a5, a6] = common::args(a);
        local_load(a1, a2, [a3, a4], [a5, a6]).map(|v| common::at(v, a0))
    });
    entry!(lines, "projected_load", |a| {
        let [a0, a1, a2, a3, a4, a5] = common::args(a);
        projected_load(a1, [a2, a3], [a4, a5]).map(|v| common::at(v, a0))
    });
    entry!(lines, "released_local_stiffness", |a| {
        let [a0, a1, a2, a3, a4, a5] = common::args(a);
        released_local_stiffness(a1, a2, a3, a4, common::release(a5)).map(|k| common::at2(k, a0))
    });
    entry!(lines, "released_fixed_end", |a| {
        let [a0, a1, a2, a3, a4, a5, a6, a7, a8] = common::args(a);
        released_fixed_end(a1, [a3, a4, a5, a6, a7, a8], common::release(a2))
            .map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_thermal", |a| {
        let [a0, a1, a2, a3, a4, a5, a6, a7] = common::args(a);
        fef_thermal(a1, a2, a3, a4, a5, a6, a7).map(|v| common::at(v, a0))
    });
    entry!(lines, "truss_solve", truss_row);
    entry!(lines, "bar_forces", bar_row);
    entry!(lines, "fef_linear", |a| {
        let [a0, a1, a2, a3, a4, a5] = common::args(a);
        fef_linear(a1, a2, a3, a4, a5).map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_axial_uniform", |a| {
        let [a0, a1, a2] = common::args(a);
        fef_axial_uniform(a1, a2).map(|v| common::at(v, a0))
    });
    entry!(lines, "fef_axial_point", |a| {
        let [a0, a1, a2, a3] = common::args(a);
        fef_axial_point(a1, a2, a3).map(|v| common::at(v, a0))
    });
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: validation_report <path>",
        )
    })?;
    let mut lines = Vec::new();
    member_functions(&mut lines);
    other_functions(&mut lines);
    fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))
}

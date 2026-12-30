# Function numbers are the numbers of the fixture records of the repository.
# Each entry gives the number and the argument names in header order.
.fixed <- list(
  frame_local_stiffness = c(0, "e", "a", "i", "l"),
  frame_global_stiffness = c(1, "e", "a", "i", "start", "end"),
  truss_global_stiffness = c(2, "e", "a", "start", "end"),
  released_local_stiffness = c(3, "e", "a", "i", "l", "release"),
  released_fixed_end = c(4, "l", "fef", "release"),
  local_load = c(5, "qx", "qy", "start", "end"),
  projected_load = c(6, "qy", "start", "end"),
  fef_uniform = c(7, "w", "l"),
  fef_partial_uniform = c(8, "w", "a", "b", "l"),
  fef_point = c(9, "p", "a", "l"),
  fef_couple = c(10, "m", "a", "l"),
  fef_linear = c(11, "w1", "w2", "a", "b", "l"),
  fef_axial_uniform = c(12, "n", "l"),
  fef_axial_point = c(13, "p", "a", "l"),
  fef_thermal = c(14, "e", "a", "i", "alpha", "dt", "dt_grad", "depth"),
  section_forces = c(15, "q", "w", "n", "l", "x"),
  section_deflection = c(16, "d", "e", "i", "w", "l", "x"),
  ldlt_solve = c(17, "a", "b"),
  work_len = c(18, "n"),
  section_forces_point = c(25, "q", "p", "a", "l", "x"),
  section_forces_linear = c(26, "q", "w1", "w2", "a", "b", "l", "x"),
  section_forces_couple = c(27, "q", "m", "a", "l", "x"),
  section_deflection_point = c(28, "d", "e", "i", "p", "a", "l", "x"),
  section_deflection_couple = c(29, "d", "e", "i", "m", "a", "l", "x"),
  section_deflection_linear = c(30, "d", "e", "i", "load", "l", "x"),
  frame_local_geometric_stiffness = c(31, "n", "l"),
  frame_global_geometric_stiffness = c(32, "n", "start", "end"),
  check_slices = c(36, "n", "work", "disp", "react"),
  timoshenko_local_stiffness = c(37, "e", "g", "a", "a_shear", "i", "l"),
  timoshenko_global_stiffness = c(38, "e", "g", "a", "a_shear", "i", "start", "end"),
  spring_local_stiffness = c(39, "e", "a", "i", "l", "k1", "k2"),
  spring_fixed_end = c(40, "e", "i", "l", "k1", "k2", "fef"),
  frame3d_rotation = c(43, "start", "end", "up"),
  frame3d_local_stiffness = c(44, "e", "g", "area", "iy", "iz", "j", "l"),
  frame3d_global_stiffness = c(45, "e", "g", "area", "iy", "iz", "j", "start", "end", "up"),
  frame3d_amplify_p_delta_af = c(46, "first_order", "p", "p_cr"),
  inclined_rotation = c(47, "cos", "sin")
)

# Functions whose flat layout has leading counts.
.counted <- list(
  frame3d_combine = 50, inclined_restrain = 51, inclined_restore = 52,
  half_bandwidth = 53, band_from_dense = 54, band_ldlt_solve = 55
)

.model <- list(
  truss_solve = 21, bar_forces = 22, frame_solve = 23, member_end_forces = 24,
  frame_solve_with_axial = 33, frame_solve_p_delta = 34, frame_solve_prescribed = 35,
  truss_solve_imposed = 41, bar_forces_imposed = 42, truss_check = 48, frame_check = 49
)

# Functions that return a square matrix, with its side.
.square <- c(
  frame_local_stiffness = 6, frame_global_stiffness = 6, truss_global_stiffness = 4,
  released_local_stiffness = 6, frame_local_geometric_stiffness = 6,
  frame_global_geometric_stiffness = 6, timoshenko_local_stiffness = 6,
  timoshenko_global_stiffness = 6, spring_local_stiffness = 6,
  frame3d_rotation = 3, frame3d_local_stiffness = 12, frame3d_global_stiffness = 12,
  inclined_rotation = 3
)

#' Number of each function in the record layout (a named integer vector).
rmf_ids <- function() {
  ids <- c(vapply(.fixed, function(s) as.integer(s[1]), 0L), unlist(.counted), unlist(.model))
  ids[order(ids)]
}

.signal <- function(res, name) {
  if (res$status == 0L) {
    return(invisible(res))
  }
  if (res$status < 0L) {
    stop(sprintf("%s: the arguments do not fit the layout (wrapper status %d)", name, res$status), call. = FALSE)
  }
  kind <- error_kind_name(res$status)
  cond <- structure(
    class = c("ricemath_frame_error", "error", "condition"),
    list(
      message = sprintf("%s: %s: argument %d, field '%s': %s", name, kind, res$status %/% 256L - 1L, res$field, res$reason),
      call = NULL, status = res$status, kind = kind, field = res$field, reason = res$reason
    )
  )
  stop(cond)
}

#' Low-level call: the list(status, out, field, reason) of the C wrapper; no error is raised.
rmf_call_raw <- function(id, values, single = FALSE) {
  .Call(rmf_call, as.integer(id), as.double(values), as.logical(single))
}

.run <- function(id, values, single, name) {
  res <- rmf_call_raw(id, values, single)
  .signal(res, name)
  res$out
}

.make_fixed <- function(name, spec, single) {
  force(name); force(spec); force(single)
  id <- as.integer(spec[1])
  nargs <- length(spec) - 1L
  fname <- if (single) paste0(name, "_f32") else name
  side <- if (name %in% names(.square)) .square[[name]] else 0
  function(...) {
    args <- list(...)
    if (length(args) != nargs) stop(sprintf("%s needs %d arguments", fname, nargs), call. = FALSE)
    if (!is.null(.u_inputs[[name]]) && .has_uncertain(args)) {
      return(.uncertain_call(name, fname, args, single))
    }
    vals <- unlist(args)
    if (name == "ldlt_solve") vals <- c(length(args[[1]]), vals)
    if (name == "check_slices") vals <- c(args[[1]], length(args[[2]]), length(args[[3]]), unlist(args[2:4]))
    out <- .run(id, vals, single, fname)
    if (name == "check_slices") {
      return(invisible(NULL))
    }
    if (side > 0) matrix(out, side, side, byrow = TRUE) else out
  }
}

for (.name in names(.fixed)) {
  assign(.name, .make_fixed(.name, .fixed[[.name]], FALSE))
  assign(paste0(.name, "_f32"), .make_fixed(.name, .fixed[[.name]], TRUE))
}
rm(.name)

.make_counted <- function(name, id, single) {
  force(name); force(id); force(single)
  fname <- if (single) paste0(name, "_f32") else name
  force(id)
  switch(name,
    frame3d_combine = function(cases, factors) {
      cases <- as.matrix(cases)
      .run(id, c(length(factors), ncol(cases), factors, as.vector(t(cases))), single, fname)
    },
    inclined_restrain = function(k, f, node, cos, sin) {
      n <- length(f)
      out <- .run(id, c(n, node, cos, sin, as.vector(t(k)), f), single, fname)
      list(k = matrix(out[seq_len(n * n)], n, n, byrow = TRUE), f = out[n * n + seq_len(n)])
    },
    inclined_restore = function(v, node, cos, sin) .run(id, c(node, cos, sin, v), single, fname),
    half_bandwidth = function(a) .run(id, c(nrow(a), as.vector(t(a))), single, fname),
    band_from_dense = function(a, bw) .run(id, c(nrow(a), bw, as.vector(t(a))), single, fname),
    band_ldlt_solve = function(band, bw, b) .run(id, c(length(b), bw, band, b), single, fname)
  )
}
for (.name in names(.counted)) {
  assign(.name, .make_counted(.name, .counted[[.name]], FALSE))
  assign(paste0(.name, "_f32"), .make_counted(.name, .counted[[.name]], TRUE))
}
rm(.name)

# A model is a list of numeric matrices, one row per item, indices from zero:
# nodes (x, y); bars (start, end, e, area) or members (start, end, e, area, inertia, release);
# supports (node, fix1..3, spring1..3); loads (node, f1..3); member_loads (member, fef1..6).
.rows <- function(m, width) {
  if (is.null(m) || length(m) == 0L) {
    return(list(0, numeric(0)))
  }
  m <- as.matrix(m)
  if (ncol(m) != width) stop(sprintf("a model table needs %d columns", width), call. = FALSE)
  list(nrow(m), as.vector(t(m)))
}

.flat_model <- function(model, truss) {
  parts <- if (truss) {
    list(.rows(model$nodes, 2), .rows(model$bars, 4), .rows(model$supports, 7), .rows(model$loads, 4))
  } else {
    list(
      .rows(model$nodes, 2), .rows(model$members, 6), .rows(model$supports, 7),
      .rows(model$loads, 4), .rows(model$member_loads, 7)
    )
  }
  c(vapply(parts, function(p) as.numeric(p[[1]]), 0), unlist(lapply(parts, function(p) p[[2]])))
}

.make_model <- function(name, id, single) {
  force(name); force(id); force(single)
  fname <- if (single) paste0(name, "_f32") else name
  truss <- grepl("truss|bar_", name)
  ndof <- function(model) nrow(as.matrix(model$nodes)) * (if (truss) 2L else 3L)
  nel <- function(model) nrow(as.matrix(if (truss) model$bars else model$members))
  go <- function(model, extra = numeric(0)) .run(id, c(.flat_model(model, truss), extra), single, fname)
  solved <- function(model, out) {
    n <- ndof(model)
    list(disp = out[seq_len(n)], react = out[n + seq_len(n)])
  }
  switch(name,
    truss_check = function(model) {
      go(model)
      invisible(TRUE)
    },
    frame_check = function(model) {
      go(model)
      invisible(TRUE)
    },
    truss_solve = function(model) solved(model, go(model)),
    frame_solve = function(model) solved(model, go(model)),
    frame_solve_with_axial = function(model, axial) solved(model, go(model, axial)),
    frame_solve_prescribed = function(model, prescribed) solved(model, go(model, prescribed)),
    truss_solve_imposed = function(model, strain, prescribed) {
      solved(model, go(model, c(length(strain), strain, prescribed)))
    },
    frame_solve_p_delta = function(model, max_iter, tol) {
      out <- go(model, c(max_iter, tol))
      r <- solved(model, out)
      r$axial <- out[2 * ndof(model) + seq_len(nel(model))]
      r$iterations <- out[length(out)]
      r
    },
    bar_forces = function(model, disp) go(model, disp),
    bar_forces_imposed = function(model, strain, disp) go(model, c(length(strain), strain, disp)),
    member_end_forces = function(model, disp) matrix(go(model, disp), ncol = 6, byrow = TRUE)
  )
}
for (.name in names(.model)) {
  assign(.name, .make_model(.name, .model[[.name]], FALSE))
  assign(paste0(.name, "_f32"), .make_model(.name, .model[[.name]], TRUE))
}
rm(.name)

error_kind <- function(code) .Call(rmf_error_kind, as.integer(code))
error_kind_name <- function(code) .Call(rmf_error_kind_name, as.integer(code))
rmf_version <- function() .Call("rmf_version", PACKAGE = "ricemathframe")

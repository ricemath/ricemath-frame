# Numbers with an uncertainty: objects of the S3 class `uncertain` are accepted under the same
# function names. The package knows only the class name and the accessors `nominal` and `std_dev`
# (a list entry or an attribute); it has no dependency on the package that defines the class.

# Inputs in C order for each function that accepts uncertain numbers.
.u_inputs <- list(
  frame_local_stiffness = c("e", "a", "i", "l"),
  frame_local_geometric_stiffness = c("n", "l"),
  released_local_stiffness = c("e", "a", "i", "l"),
  timoshenko_local_stiffness = c("e", "g", "a", "a_shear", "i", "l"),
  spring_local_stiffness = c("e", "a", "i", "l", "k1", "k2"),
  inclined_rotation = c("cos", "sin"),
  fef_uniform = c("w", "l"),
  fef_partial_uniform = c("w", "a", "b", "l"),
  fef_point = c("p", "a", "l"),
  fef_couple = c("m", "a", "l"),
  fef_linear = c("w1", "w2", "a", "b", "l"),
  fef_axial_uniform = c("n", "l"),
  fef_axial_point = c("p", "a", "l"),
  fef_thermal = c("e", "a", "i", "alpha", "dt", "dt_grad", "depth"),
  frame3d_local_stiffness = c("e", "g", "area", "iy", "iz", "j", "l"),
  frame3d_amplify_p_delta_af = c("first_order", "p", "p_cr")
)

.u_side <- c(`36` = 6L, `9` = 3L, `144` = 12L)

# The plain test comes first: the class is looked at only for an argument that is not a number.
.is_uncertain <- function(x) !is.numeric(x) && inherits(x, "uncertain")
.has_uncertain <- function(args) any(vapply(args, .is_uncertain, NA))

.u_get <- function(x, field) {
  value <- if (is.list(x)) x[[field]] else NULL
  if (is.null(value)) value <- attr(x, field, exact = TRUE)
  if (is.null(value)) stop(sprintf("an uncertain number needs the accessor '%s'", field), call. = FALSE)
  as.numeric(value)
}

.u_condition <- function(res, name) {
  kind <- error_kind_name(res$status)
  cls <- switch(kind,
    bad_std_dev = "ricemath_frame_bad_std_dev",
    bad_correlation = "ricemath_frame_bad_correlation",
    unavailable = "ricemath_frame_unavailable",
    NULL
  )
  structure(
    class = c(cls, "ricemath_frame_error", "error", "condition"),
    list(
      message = sprintf("%s: %s: argument %d, field '%s': %s", name, kind, res$status %/% 256L - 1L, res$field, res$reason),
      call = NULL, status = res$status, kind = kind, field = res$field, reason = res$reason
    )
  )
}

# The same object in two arguments is fully correlated; otherwise the inputs are independent.
.u_corr <- function(args) {
  n <- length(args)
  m <- diag(n)
  linked <- FALSE
  for (i in seq_len(n)) {
    for (j in seq_len(n)) {
      if (i < j && .is_uncertain(args[[i]]) && .is_uncertain(args[[j]]) &&
        identical(args[[i]], args[[j]]) && .u_get(args[[i]], "std_dev") > 0) {
        m[i, j] <- 1
        m[j, i] <- 1
        linked <- TRUE
      }
    }
  }
  if (linked) as.numeric(t(m)) else NULL
}

.u_warn <- function(input, fname) {
  cond <- structure(
    class = c("ricemath_frame_near_limit", "warning", "condition"),
    list(
      message = sprintf("%s: near_limit: input '%s' is within 2 std_dev of the end of its range", fname, input),
      call = NULL, input = input
    )
  )
  warning(cond)
}

.u_field <- function(res, k, nin, xs) {
  total <- NULL
  for (i in seq_len(nin)) {
    g <- res$grad[(k - 1L) * nin + i]
    if (!.is_uncertain(xs[[i]]) || g == 0) next
    term <- g * (xs[[i]] - .u_get(xs[[i]], "nominal"))
    total <- if (is.null(total)) term else total + term
  }
  if (is.null(total)) {
    first <- which(vapply(xs, .is_uncertain, NA))[1L]
    total <- 0 * (xs[[first]] - .u_get(xs[[first]], "nominal"))
  }
  res$value[k] + total
}

.uncertain_call <- function(name, fname, args, single) {
  inputs <- .u_inputs[[name]]
  nin <- length(inputs)
  rel <- if (length(args) > nin) as.integer(args[[nin + 1L]]) else 0L
  xs <- args[seq_len(nin)]
  value <- vapply(xs, function(x) if (.is_uncertain(x)) .u_get(x, "nominal") else as.numeric(x), 0)
  spread <- vapply(xs, function(x) if (.is_uncertain(x)) .u_get(x, "std_dev") else 0, 0)
  res <- .Call(rmf_propagate, name, value, spread, .u_corr(xs), rel, as.logical(single))
  if (res$status != 0L) {
    if (res$status < 0L) stop(sprintf("%s: the arguments do not fit the layout (wrapper status %d)", fname, res$status), call. = FALSE)
    stop(.u_condition(res, fname))
  }
  count <- length(res$value)
  fields <- vector("list", count)
  unavailable <- character(0)
  near <- character(0)
  for (k in seq_len(count)) {
    note <- res$note[k]
    if (bitwAnd(note, 255L) == 2L) {
      fields[[k]] <- NA_real_
      unavailable[[if (count > 1L) sprintf("[%d]", k) else "value"]] <- .Call(rmf_note_text, note)
      next
    }
    if (bitwAnd(note, 255L) == 1L && note %/% 256L > 0L) near <- union(near, inputs[note %/% 256L])
    fields[[k]] <- .u_field(res, k, nin, xs)
  }
  for (input in near) .u_warn(input, fname)
  side <- .u_side[as.character(count)]
  if (count == 1L && length(unavailable) == 0L) {
    return(fields[[1L]])
  }
  if (!is.na(side)) fields <- matrix(fields, side, side, byrow = TRUE)
  structure(fields, unavailable = unavailable, class = "rmf_uncertain_result")
}

print.rmf_uncertain_result <- function(x, ...) {
  un <- attr(x, "unavailable")
  y <- unclass(x)
  attr(y, "unavailable") <- NULL
  print(y, ...)
  if (length(un) > 0L) {
    cat("unavailable:\n")
    for (k in names(un)) cat(sprintf("  %s: %s\n", k, un[[k]]))
  }
  invisible(x)
}

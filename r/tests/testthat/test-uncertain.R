# A small test class with the accessors and the operators of an uncertain number; no network.
# Terms are tracked to first order, so x - x is exact.
mk <- function(nominal, std_dev, terms = NULL, id = NULL) {
  if (is.null(id)) id <- paste0("s", sample.int(1e9, 1))
  if (is.null(terms)) terms <- stats::setNames(list(c(1, std_dev)), id)
  structure(list(nominal = nominal, std_dev = std_dev, terms = terms), class = "uncertain")
}
.lift <- function(x) if (inherits(x, "uncertain")) x else mk(as.numeric(x), 0, terms = list())
.comb <- function(a, b, ca, cb, value) {
  terms <- list()
  for (k in union(names(a$terms), names(b$terms))) {
    ta <- if (is.null(a$terms[[k]])) c(0, 0) else a$terms[[k]]
    tb <- if (is.null(b$terms[[k]])) c(0, 0) else b$terms[[k]]
    terms[[k]] <- c(ca * ta[1] + cb * tb[1], if (ta[2] > 0) ta[2] else tb[2])
  }
  sd <- sqrt(sum(vapply(terms, function(t) (t[1] * t[2])^2, 0)))
  mk(value, sd, terms = terms)
}
Ops.uncertain <- function(e1, e2) {
  a <- .lift(e1)
  b <- .lift(e2)
  switch(.Generic,
    "+" = .comb(a, b, 1, 1, a$nominal + b$nominal),
    "-" = .comb(a, b, 1, -1, a$nominal - b$nominal),
    "*" = if (length(b$terms) == 0L) {
      .comb(a, b, b$nominal, 0, a$nominal * b$nominal)
    } else {
      .comb(b, a, a$nominal, 0, a$nominal * b$nominal)
    },
    stop("not supported")
  )
}

# A real class registers its operators; the package calls them from its own namespace.
registerS3method("Ops", "uncertain", Ops.uncertain)

# Given plain numbers, when a function runs, then the result is the plain matrix.
test_that("the plain call does not change", {
  expect_true(is.matrix(frame_local_stiffness(1, 1, 1, 1)))
  expect_true(is.numeric(fef_uniform(2, 5)))
})

# Given an uncertain input, when fef_uniform runs, then the value has the plain bits and the
# std_dev follows the derivative (fef_uniform is linear in w).
test_that("an uncertain input gives value and std_dev", {
  plain <- fef_uniform(2, 5)
  out <- fef_uniform(mk(2, 0.1), 5)
  expect_equal(vapply(out, function(f) f$nominal, 0), plain)
  expect_equal(vapply(out, function(f) f$std_dev, 0), abs(plain / 2) * 0.1, tolerance = 1e-12)
  expect_equal(fef_uniform(mk(2, 0), 5)[[1]]$std_dev, 0)
})

# Given one uncertain input used in two calls, when the results are subtracted, then it cancels.
test_that("x - x is exact", {
  w <- mk(2, 0.1)
  a <- fef_uniform(w, 5)
  b <- fef_uniform(w, 5)
  expect_equal(vapply(seq_along(a), function(k) (a[[k]] - b[[k]])$std_dev, 0), rep(0, 6))
})

# Given a bad std_dev, when a function runs, then the error names the input.
test_that("a bad std_dev is an error that names the input", {
  err <- tryCatch(fef_uniform(mk(2, -1), 5), error = function(e) e)
  expect_s3_class(err, "ricemath_frame_bad_std_dev")
  expect_match(conditionMessage(err), "std_dev")
  expect_equal(err$field, "w")
})

# Given an input within 2 std_dev of its limit, when a function runs, then there is a warning
# of class ricemath_frame_near_limit that names the input, and the full result.
test_that("near_limit is a warning with the result", {
  out <- NULL
  expect_warning(out <- fef_uniform(2, mk(0.1, 0.06)), class = "ricemath_frame_near_limit")
  expect_length(out, 6)
  w <- tryCatch(fef_uniform(2, mk(0.1, 0.06)), warning = function(w) w)
  expect_equal(w$input, "l")
})

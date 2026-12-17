# Given input the C library rejects, when a function is called, then the caller gets an
# R error with the status and the field, and the process goes on.
test_that("rejected input gives a classed error and the session continues", {
  err <- tryCatch(frame_local_stiffness(1, 1, 1, -1), error = function(e) e)
  expect_s3_class(err, "ricemath_frame_error")
  expect_gt(err$status, 0L)
  expect_equal(err$kind, "invalid_input")
  expect_true(nzchar(err$field))
  expect_error(frame_local_stiffness_f32(1, 1, 1, NaN), class = "ricemath_frame_error")
  expect_equal(frame_local_stiffness(1, 1, 1, 1)[1, 1], 1)
})

test_that("a wrong number of arguments is an ordinary R error", {
  expect_error(frame_local_stiffness(1, 2), "needs 4 arguments")
  res <- rmf_call_raw(0L, c(1, 2, 3), FALSE)
  expect_lt(res$status, 0L)
  expect_equal(rmf_call_raw(9999L, numeric(0), FALSE)$status, -3L)
})

test_that("model errors are reported, not fatal", {
  model <- list(nodes = rbind(c(0, 0), c(1, 0)), bars = rbind(c(0, 5, 1, 1)))
  expect_error(truss_check(model), class = "ricemath_frame_error")
  expect_error(truss_solve(model), class = "ricemath_frame_error")
  expect_error(truss_check(list(nodes = rbind(c(0, 0)), bars = rbind(c(0, 1))))) # bad width
})

# Given each function without fixture records, when called, then the result agrees with
# an independent R computation or with a defining property.
test_that("a truss solve satisfies equilibrium", {
  model <- list(
    nodes = rbind(c(0, 0), c(1, 0)),
    bars = rbind(c(0, 1, 100, 2)),
    supports = rbind(c(0, 1, 1, 0, 0, 0, 0), c(1, 0, 1, 0, 0, 0, 0)),
    loads = rbind(c(1, 10, 0, 0))
  )
  res <- truss_solve(model)
  expect_equal(res$disp[3], 10 / (100 * 2))
  expect_equal(res$react[1], -10)
  expect_equal(bar_forces(model, res$disp), 10)
})

test_that("the 3-D rotation is orthogonal and the combination is linear", {
  r <- frame3d_rotation(c(0, 0, 0), c(1, 2, 2), c(0, 0, 1))
  expect_equal(r %*% t(r), diag(3), tolerance = 1e-12)
  expect_equal(frame3d_combine(rbind(c(1, 2), c(3, 4)), c(2, 1)), c(5, 8))
  expect_equal(inclined_rotation(1, 0), diag(3))
})

test_that("banded and dense solves agree with base R", {
  a <- rbind(c(4, 1, 0), c(1, 4, 1), c(0, 1, 4))
  b <- c(1, 2, 3)
  expect_equal(half_bandwidth(a), 1)
  band <- band_from_dense(a, 1)
  expect_equal(band_ldlt_solve(band, 1, b), as.vector(solve(a, b)), tolerance = 1e-12)
})

test_that("single precision agrees with double precision to single rounding", {
  expect_equal(fef_uniform_f32(2, 4), fef_uniform(2, 4), tolerance = 1e-6)
  expect_equal(inclined_restore(c(1, 2, 3, 4, 5, 6), 0, 1, 0), c(1, 2, 3, 4, 5, 6))
})

test_that("version and error names come from the C library", {
  expect_match(rmf_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
  expect_equal(error_kind_name(1L), "invalid_input")
  expect_equal(error_kind(1L + 256L), 1L)
})

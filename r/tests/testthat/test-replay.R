# Given the fixture results of the Rust crate (RICEMATH_FRAME_RESULTS), when every record is
# replayed through the package, then status, field and result bits agree.
hex_to_double <- function(h) {
  if (length(h) == 0L) return(numeric(0))
  pairs <- matrix(strtoi(substring(rep(h, each = 8L), rep(seq(1, 15, 2), times = length(h)), rep(seq(2, 16, 2), times = length(h))), 16L), nrow = 8L)
  bytes <- as.raw(pairs[8:1, , drop = FALSE])
  readBin(bytes, "double", n = length(h), endian = "little")
}

double_to_hex <- function(x) {
  if (length(x) == 0L) return("-")
  raw <- writeBin(x, raw(), endian = "big")
  paste(vapply(seq_along(x), function(i) paste(sprintf("%02x", as.integer(raw[(8 * i - 7):(8 * i)])), collapse = ""), ""), collapse = ",")
}

test_that("every fixture record replays with equal status, field and bits", {
  path <- Sys.getenv("RICEMATH_FRAME_RESULTS")
  expect_true(nzchar(path), info = "RICEMATH_FRAME_RESULTS must name the fixture results file")
  lines <- readLines(path)
  last <- lines[length(lines)]
  expect_match(last, "^END [0-9]+$")
  end <- as.integer(sub("^END ", "", last))
  lines <- lines[-length(lines)]
  expect_equal(length(lines), end)
  differences <- character(0)
  seen <- character(0)
  for (line in lines) {
    col <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (length(col) == 7L) col <- c(col, "")
    expect_equal(length(col), 8L)
    single <- col[2] == "f32"
    fn <- as.integer(col[3])
    values <- if (col[5] == "-") numeric(0) else hex_to_double(strsplit(col[5], ",", fixed = TRUE)[[1]])
    res <- rmf_call_raw(fn, values, single)
    got <- if (res$status == 0L) double_to_hex(res$out) else "-"
    field <- if (res$status > 0L && nzchar(res$field)) res$field else "-"
    seen <- c(seen, paste(col[2], fn))
    if (res$status != as.integer(col[7]) || got != col[6] || field != col[8]) {
      differences <- c(differences, sprintf("%s %d %s: status %d/%s field %s/%s bits %s/%s", col[2], fn, col[4], res$status, col[7], field, col[8], got, col[6]))
    }
  }
  expect_equal(head(differences, 10L), character(0))
  for (id in setdiff(0:42, c(19L, 20L))) {
    for (type in c("f64", "f32")) expect_true(paste(type, id) %in% seen, info = paste("no record for", type, id))
  }
})

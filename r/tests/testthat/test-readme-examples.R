# Given the R page README.md, when its R examples run in order in one new environment,
# then every example runs without an error. Installation commands are not R code and are not
# in a r block. A block with no assignment (<-) only shows how a function is called, so it is left out.
# When the page is missing, the test fails.
test_that("the examples of the R page run in order", {
  page <- file.path("..", "..", "README.md")
  expect_true(file.exists(page), info = "the R page README.md is missing")
  skip_if_not(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  open <- grep("^```r\\s*$", lines)
  close <- grep("^```\\s*$", lines)
  blocks <- character(0)
  for (start in open) {
    end <- close[close > start][1]
    expect_false(is.na(end), info = "an r example block has no closing fence")
    blocks <- c(blocks, paste(lines[(start + 1):(end - 1)], collapse = "\n"))
  }
  examples <- blocks[grepl("<-", blocks, fixed = TRUE)]
  expect_gt(length(examples), 0L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(examples)) {
    result <- tryCatch({
      eval(parse(text = examples[[i]]), envir = env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(result, info = paste("example", i, "stopped"))
  }
})

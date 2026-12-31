I will inspect the worked examples test and the packaged crate failure.
I will preserve the existing examples and adapt the test so package consumers can run it.
Then I will run the focused Rust test and relevant page checks.
The test used include_str!, which fails at compile time in the unpacked crate because docs/ is excluded.
I replaced it with a runtime docs-folder guard; next I will run the repository and packaged-crate test.

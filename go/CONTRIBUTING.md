# Contributing

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in the repository. A change starts there. Then change the Go code to match.

## Test

- In this folder, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these Go steps: `gofumpt -l`, `goimports -l`, `go build`, `go vet`, `staticcheck` and `golangci-lint run`. The file `.golangci.yml` in this folder holds the lint settings. The formatters must print nothing.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository. Do not edit them by hand. The gate checks that they are the same.

## Report a problem

Open an issue at https://github.com/ricemath/ricemath-frame/issues.

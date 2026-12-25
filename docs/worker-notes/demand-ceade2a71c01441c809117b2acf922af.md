Plan: fix gate findings: cargo fmt on tests/ada_coverage.rs, gofumpt/goimports on go/uncertain_global*.go. Run only fmt checks.
Ran gofumpt/goimports -w on go/uncertain_global*.go; go build/vet/test pass. Done.

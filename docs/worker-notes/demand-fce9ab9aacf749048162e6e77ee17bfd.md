Plan: fix the 3 golangci/staticcheck findings in go/uncertain_global*.go (unused rows6, flat2; funlen on globalCases; unlambda; revive comment name).
Then run focused go tests/lint only.
Fixed lint: renamed comment, split globalCases into 4, removed unlambda. golangci 0 issues, staticcheck clean, go test ok.

# Install

## Requirements

- Go 1.24 or later. This is the `go` line of [go.mod](go.mod).
- No C compiler. The package is pure Go.

## Install the module

```sh
go get ricemath.com/frame@latest
```

To fix a version, use `@v<version>`, for example:

```sh
go get ricemath.com/frame@v0.1.1
```

Import the package:

```go
import "ricemath.com/frame"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/frame"
)

func main() {
	k, _ := frame.LocalStiffness(200000000.0, 0.004, 8e-05, 4.0)
	fmt.Println(k[0][0])
}
```

Run it with `go run .`. It prints `200000`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your application while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-frame
cd ricemath-frame/go
go test ./...
```

The tests that need the repository files run only in a clone.

## For maintainers

The folder `cgo/` holds a second package that calls the Rust C library. Build it with the tag `ricemath_capi`:

```sh
go test -tags ricemath_capi ./cgo/...
```

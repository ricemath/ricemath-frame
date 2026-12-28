# ricemath-frame for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how beams and bars move and what forces they carry.
It returns displacements, support reactions and member forces.
It calculates mechanics. A qualified person must check each structural use.
It does not decide whether a design is safe.

The Kotlin package is a thin layer over the Java classes.
It adds named arguments, default arguments and result fields with names.
It does no calculation of its own and it makes no native call of its own.
Use it on a desktop JVM or a server JVM. Use Java 22 or later.
The package does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`.
You also build the native library. Run these steps in the repository root.

```sh
cargo build --release -p ricemath-frame-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/frame/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/frame/kotlin/*.kt
```

Add `target/kotlin/classes`, `target/kotlin/java` and the Kotlin standard library to the class path.
The native file is `libricemath_frame_capi.so` on Linux, `libricemath_frame_capi.dylib` on macOS, or `ricemath_frame_capi.dll` on Windows.
Its platform and architecture must match your JVM.
Set `-Dricemath.frame.lib` to the absolute path of that file.
Always run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.kt`.

```kotlin
import com.ricemath.frame.FrameException
import com.ricemath.frame.kotlin.Frame
import com.ricemath.frame.kotlin.Measured

fun main() {
    val forces = Frame.fefUniform(w = -2.0, l = 3.0)
    println(forces)
    try {
        Frame.fefUniform(w = 1.0, l = -1.0)
    } catch (error: FrameException) {
        println(error.kind.name + ": " + error.field)
    }
    val measured = Frame.fefUniform(w = Measured(value = -2.0), l = Measured(value = 3.0))
    val shear = measured["v1"]
    println(shear.value.toString() + " +/- " + shear.stdDev.toString())
    val note = if (shear.note != null) {
        shear.note
    } else if (shear.warnings.isNotEmpty()) {
        shear.warnings.joinToString(separator = "; ")
    } else {
        "none"
    }
    println("note: " + note)
}
```

```sh
kotlinc -jvm-target 22 -cp target/kotlin/classes:target/kotlin/java -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -cp target/kotlin/example:target/kotlin/classes:target/kotlin/java -Dricemath.frame.lib="$PWD/target/release/libricemath_frame_capi.so" ExampleKt
```

Output:

```text
PENDING
```

## Errors

`FrameException` is the Java exception. It is unchecked.
Read `kind`, then `field`, then `reason`.
The message is the kind, the field and the reason, separated by colons.
`kind` is `INVALID_INPUT`, `UNSTABLE`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_STD_DEV`, `BAD_CORRELATION` or `UNAVAILABLE`.
The other public fields copy the C detail: `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
`set` uses bits 1, 2, 4, 8 and 16 for the five optional numeric fields, in that order.
A bad array length fails in Java before the native call.
A null reference fails in Java before the native call.

## A result with a standard deviation

Call the same function with `Measured` arguments.
`Measured` takes `value` and `stdDev`. The default of `stdDev` is 0. That input is exact.
Each field of the result is an `Uncertain` value.
Read `value` for the same bits as the plain call.
Read `stdDev` for the standard deviation, in the unit of that output.
Read `gradient` for the partial derivatives, in the order of the plain inputs.
Read `warnings` for a near-limit note. The result is still valid.
Read `note` for the reason when the output has no standard deviation.
`note` is null when a standard deviation exists.
A warning is not a failure. An unavailable note means that field has no usable value.

Propagate calls take `value`, `stdDev` and `corr`.
The default of `corr` is null. Null means that the inputs are independent.
A release code has the default 0 (neither end).
A length argument has the default of the matching array size.

## Functions

The float form and the uncertain form share the line of the plain form.
Inputs show the units. The result shows the unit.
A `bulk` call and a `batch` call each have a line.
A form that the Java package does not expose is not a Kotlin call.
Those C functions are listed in `not-in-this-package.tsv`.

<!-- gen:kotlin-functions -->
<!-- /gen:kotlin-functions -->

## Release notes

The Kotlin package calls the Java classes of this library.
It adds named arguments, default arguments and named result fields.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

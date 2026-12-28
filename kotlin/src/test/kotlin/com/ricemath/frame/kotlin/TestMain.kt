// Tests for the Kotlin package. Run from the repository root.
package com.ricemath.frame.kotlin

import com.ricemath.frame.FrameException
import java.nio.file.Files
import java.nio.file.Path

/** Run one named test: coverage, replay, errors or page. */
fun main(args: Array<String>) {
    if (args.isEmpty()) {
        val message = "name the test"
        throw IllegalArgumentException(message)
    }
    when (args[0]) {
        "coverage" -> coverage()
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page()
        else -> {
            val message = "unknown test " + args[0]
            throw IllegalArgumentException(message)
        }
    }
}

private fun readText(path: String): String = Files.readString(Path.of(path))

/** Fail when a C function has no wrapper call and no reason line. */
fun coverage() {
    val header = readText("capi/include/ricemath_frame.h") +
        "\n" + readText("capi/include/ricemath_frame_uncertain.h")
    val names = Regex("""rm_frame_([A-Za-z0-9_]+)\s*\(""").findAll(header)
        .map { it.groupValues[1] }
        .toSet()
    if (names.isEmpty()) {
        val message = "the C headers list no function"
        throw IllegalStateException(message)
    }
    val builder = StringBuilder()
    val walked = Files.walk(Path.of("kotlin/src/main/kotlin"))
    try {
        val iterator = walked.iterator()
        while (iterator.hasNext()) {
            val path = iterator.next()
            if (path.toString().endsWith(".kt")) {
                builder.append('\n')
                builder.append(Files.readString(path))
            }
        }
    } finally {
        walked.close()
    }
    val sources = builder.toString()
    val excused = HashMap<String, String>()
    for (line in readText("kotlin/not-in-this-package.tsv").lineSequence()) {
        if (line.isBlank() || line.startsWith("#")) {
            continue
        }
        val parts = line.split("\t")
        if (parts.size < 2 || parts[1].isBlank()) {
            val message = "missing reason for " + parts[0]
            throw IllegalStateException(message)
        }
        excused[parts[0]] = parts[1]
    }
    val missing = ArrayList<String>()
    for (name in names.sorted()) {
        val needle = Regex("""rm_frame_""" + Regex.escape(name) + """(?![A-Za-z0-9_])""")
        if (!needle.containsMatchIn(sources) && name !in excused) {
            missing.add(name)
        }
    }
    if (missing.isNotEmpty()) {
        val message = "no Kotlin call and no reason: " + missing.joinToString(", ")
        throw IllegalStateException(message)
    }
    println("coverage: " + names.size + " C functions")
}

/** Fail on a bad input, a bad standard deviation, or a result with no fields. */
fun errors() {
    try {
        Frame.fefUniform(w = 1.0, l = -1.0)
        val message = "missing error"
        throw IllegalStateException(message)
    } catch (error: FrameException) {
        if (error.kind != FrameException.Kind.INVALID_INPUT || error.field != "l") {
            val message = error.kind.name + " " + error.field
            throw IllegalStateException(message)
        }
    }
    try {
        Measured(1.0, -1.0)
        val message = "missing std dev error"
        throw IllegalStateException(message)
    } catch (error: FrameException) {
        if (error.kind != FrameException.Kind.BAD_STD_DEV) {
            val message = error.kind.name
            throw IllegalStateException(message)
        }
    }
    val row = Frame.fefUniform(w = Measured(value = -2.0), l = Measured(value = 3.0))
    val shear = row["v1"]
    if (shear.stdDev < 0.0) {
        val message = "stdDev"
        throw IllegalStateException(message)
    }
    println("errors: ok " + shear.value + " +/- " + shear.stdDev + " note " + (shear.note ?: "none"))
}

/** Fail when the page still says that the package is in preparation. */
fun page() {
    val text = readText("kotlin/README.md")
    if (text.contains("<!-- package: in preparation -->")) {
        val message = "package in preparation"
        throw IllegalStateException(message)
    }
    if (!text.contains("## Example") || !text.contains("## Release notes")) {
        val message = "page sections"
        throw IllegalStateException(message)
    }
    if (!text.contains("### frame_local_stiffness") || !text.contains("| `fef_uniform` |")) {
        val message = "function table"
        throw IllegalStateException(message)
    }
    println("page: ok")
}

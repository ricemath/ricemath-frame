// DO NOT EDIT. tools/gen_kotlin.py writes this file.
// Generated types. Change the generator, then run it again.
package com.ricemath.frame.kotlin

import com.ricemath.frame.Measured as JMeasured
import com.ricemath.frame.Uncertain as JUncertain

/**
 * A number and its standard deviation.
 * A standard deviation of 0 is an exact input.
 *
 * @property value the nominal value
 * @property stdDev the standard deviation, not negative
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    private val javaForm: JMeasured = JMeasured(value, stdDev)

    /** Return the Java measured value. */
    fun toJava(): JMeasured = javaForm
}

/**
 * One output, its standard deviation and its note.
 *
 * @property value the nominal value
 * @property stdDev the standard deviation, in the unit of the output
 * @property gradient partial derivatives, in the order of the plain inputs
 * @property warnings near-limit notes; the result is still valid
 * @property note the unavailable reason, or null when a standard deviation exists
 */
class Uncertain(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val warnings: List<String>,
    val note: String?,
)

/**
 * Double results with a name for each field.
 *
 * @property names field names, in result order
 * @property values the values, in the same order
 */
class NamedDoubles(val names: List<String>, val values: DoubleArray) {
    /** Return the named field. */
    operator fun get(name: String): Double = values[indexOf(names, name)]

    /** Return the fields as text. */
    override fun toString(): String = renderDoubles(names, values)
}

/**
 * Float results with a name for each field.
 *
 * @property names field names, in result order
 * @property values the values, in the same order
 */
class NamedFloats(val names: List<String>, val values: FloatArray) {
    /** Return the named field. */
    operator fun get(name: String): Float = values[indexOf(names, name)]

    /** Return the fields as text. */
    override fun toString(): String = renderFloats(names, values)
}

/**
 * Uncertain results with a name for each field.
 *
 * @property names field names, in result order
 * @property items one uncertain value for each field
 */
class NamedUncertain(val names: List<String>, val items: List<Uncertain>) {
    /** Return the named field. */
    operator fun get(name: String): Uncertain = items[indexOf(names, name)]

    /** Return the fields as text. */
    override fun toString(): String = renderUncertain(names, items)
}

/** Return the Kotlin view of one Java uncertain value. */
fun fromJava(raw: JUncertain): Uncertain {
    if (!raw.isAvailable) {
        return Uncertain(
            Double.NaN, Double.NaN, doubleArrayOf(), emptyList(),
            raw.unavailableReason,
        )
    }
    return Uncertain(raw.value, raw.stdDev, raw.gradient, raw.warnings.toList(), null)
}

/** Choose fixed names when they match the width. */
internal fun chooseNames(fixed: List<String>?, size: Int): List<String> {
    if (fixed != null && fixed.size == size) {
        return fixed
    }
    return List(size) { index -> "v" + index }
}

/** Wrap a Java double array. */
internal fun namedDoubles(raw: DoubleArray, fixed: List<String>?): NamedDoubles {
    return NamedDoubles(chooseNames(fixed, raw.size), raw)
}

/** Wrap a Java float array. */
internal fun namedFloats(raw: FloatArray, fixed: List<String>?): NamedFloats {
    return NamedFloats(chooseNames(fixed, raw.size), raw)
}

/** Wrap a Java uncertain array. */
internal fun namedUncertain(
    raw: Array<JUncertain>,
    fixed: List<String>?,
): NamedUncertain {
    val items = raw.map { item -> fromJava(item) }
    return NamedUncertain(chooseNames(fixed, items.size), items)
}

private fun indexOf(names: List<String>, name: String): Int {
    val index = names.indexOf(name)
    if (index < 0) {
        val message = "no field " + name
        throw IllegalArgumentException(message)
    }
    return index
}

private fun renderDoubles(names: List<String>, values: DoubleArray): String {
    return names.indices.joinToString(", ") { index ->
        names[index] + "=" + values[index]
    }
}

private fun renderFloats(names: List<String>, values: FloatArray): String {
    return names.indices.joinToString(", ") { index ->
        names[index] + "=" + values[index]
    }
}

private fun renderUncertain(names: List<String>, items: List<Uncertain>): String {
    return names.indices.joinToString(", ") { index ->
        val item = items[index]
        names[index] + "=" + item.value + " +/- " + item.stdDev
    }
}

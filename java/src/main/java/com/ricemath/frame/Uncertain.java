package com.ricemath.frame;

import java.util.Arrays;
import java.util.List;

/**
 * One output with its standard deviation and its gradient. An output that is unavailable has a
 * reason; reading its value, standard deviation or gradient throws a {@link FrameException}.
 *
 * @param value the value (the bits of the plain result)
 * @param stdDev the standard deviation, in the unit of the output
 * @param gradient the partial derivatives with respect to the inputs, in the order of the plain call
 * @param warnings near_limit warnings that name an input; empty when there is none
 * @param unavailableReason null, or the reason that this output has no correct standard deviation
 */
public record Uncertain(double value, double stdDev, double[] gradient, List<String> warnings,
                        String unavailableReason) {
    /** Copies the lists so that the record does not change. */
    public Uncertain {
        warnings = List.copyOf(warnings);
        gradient = gradient == null ? null : gradient.clone();
    }

    /**
     * Tests the output.
     *
     * @return true when the output has a value and a standard deviation
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private void require() {
        if (unavailableReason != null) {
            throw new FrameException(FrameException.Kind.UNAVAILABLE, "", unavailableReason);
        }
    }

    /**
     * The value.
     *
     * @return the value
     * @throws FrameException of kind UNAVAILABLE if the output is unavailable
     */
    @Override
    public double value() {
        require();
        return value;
    }

    /**
     * The standard deviation.
     *
     * @return the standard deviation
     * @throws FrameException of kind UNAVAILABLE if the output is unavailable
     */
    @Override
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * The gradient.
     *
     * @return a copy of the partial derivatives
     * @throws FrameException of kind UNAVAILABLE if the output is unavailable
     */
    @Override
    public double[] gradient() {
        require();
        return gradient == null ? new double[0] : gradient.clone();
    }

    /** {@inheritDoc} */
    @Override
    public String toString() {
        if (unavailableReason != null) return "unavailable: " + unavailableReason;
        String text = value + " +/- " + stdDev;
        return warnings.isEmpty() ? text : text + " (warning: " + String.join("; ", warnings) + ")";
    }

    /** {@inheritDoc} */
    @Override
    public boolean equals(Object other) {
        return other instanceof Uncertain u && Double.compare(value, u.value) == 0
            && Double.compare(stdDev, u.stdDev) == 0 && Arrays.equals(gradient, u.gradient)
            && warnings.equals(u.warnings) && java.util.Objects.equals(unavailableReason, u.unavailableReason);
    }

    /** {@inheritDoc} */
    @Override
    public int hashCode() {
        return java.util.Objects.hash(value, stdDev, Arrays.hashCode(gradient), warnings, unavailableReason);
    }
}

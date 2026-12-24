package com.ricemath.frame;

/**
 * A number with its standard deviation. A standard deviation of 0 is an exact input; for a
 * temperature it is a difference.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation: not negative, not infinite, not NaN
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws FrameException of kind BAD_STD_DEV if stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0) || Double.isInfinite(stdDev)) {
            throw new FrameException(FrameException.Kind.BAD_STD_DEV, "std_dev",
                "std_dev is negative, infinite or NaN");
        }
    }

    /**
     * An input without uncertainty.
     *
     * @param x the exact value
     * @return x with standard deviation 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}

package com.ricemath.frame;

/** Plain Java regression entry point. */
public final class FrameTest {
    private FrameTest() { }
    /** Run checks. @param args unused */
    public static void main(String[] args) {
        double[] out = Frame.fefUniform(-2.0, 3.0);
        if (out.length != 6 || out[1] != 3.0) throw new AssertionError();
    }
}

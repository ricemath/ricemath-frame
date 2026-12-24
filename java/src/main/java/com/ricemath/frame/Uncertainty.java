package com.ricemath.frame;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** The call of the C functions with the ending _propagate. */
final class Uncertainty {
    private Uncertainty() { }
    private static final System.Logger LOG = System.getLogger("com.ricemath.frame");

    static Uncertain[] run(String name, String[] inputs, int outputs, Measured[] measured, int release) {
        double[] value = new double[measured.length];
        double[] stdDev = new double[measured.length];
        for (int i = 0; i < measured.length; i++) {
            value[i] = measured[i].value();
            stdDev[i] = measured[i].stdDev();
        }
        return propagate(name, inputs, outputs, value, stdDev, null, release);
    }

    static Uncertain[] propagate(String name, String[] inputs, int outputs, double[] value,
                                 double[] stdDev, double[] corr, int release) {
        int n = inputs.length;
        Native.requireLength(value, n, "value");
        Native.requireLength(stdDev, n, "std_dev");
        if (corr != null) Native.requireLength(corr, (long) n * n, "corr");
        double[] outValue = new double[outputs];
        double[] outStdDev = new double[outputs];
        int[] outNote = new int[outputs];
        double[] outGrad = new double[outputs * n];
        if (release >= 0) {
            Native.call(name + "_propagate", "PPPiPPPP", value, stdDev, corr, release,
                outValue, outStdDev, outNote, outGrad);
        } else {
            Native.call(name + "_propagate", "PPPPPPP", value, stdDev, corr,
                outValue, outStdDev, outNote, outGrad);
        }
        Uncertain[] result = new Uncertain[outputs];
        List<String> logged = new ArrayList<>();
        for (int o = 0; o < outputs; o++) {
            double[] gradient = Arrays.copyOfRange(outGrad, o * n, o * n + n);
            int kind = outNote[o] & 255;
            int position = outNote[o] >> 8;
            String input = position >= 1 && position <= n ? inputs[position - 1] : null;
            List<String> warnings = new ArrayList<>();
            String reason = null;
            if (kind == 1) {
                String text = "near_limit: " + input;
                warnings.add(text);
                if (!logged.contains(text)) logged.add(text);
            } else if (kind == 2) {
                reason = Native.fixedString("note_text", outNote[o])
                    + (input == null ? "" : " (input " + input + ")");
            }
            result[o] = new Uncertain(outValue[o], outStdDev[o], gradient, warnings, reason);
        }
        if (!logged.isEmpty()) {
            LOG.log(System.Logger.Level.WARNING, name + ": " + String.join("; ", logged));
        }
        return result;
    }
}

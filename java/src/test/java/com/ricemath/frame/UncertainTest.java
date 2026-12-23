package com.ricemath.frame;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;

/** Tests of the uncertain overloads; run from the repository root. */
public final class UncertainTest {
    private UncertainTest() { }
    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static String camel(String name) {
        String[] words = name.split("_");
        StringBuilder out = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            out.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return out.toString();
    }
    private static boolean sameBits(double[] a, Uncertain[] b) {
        for (int i = 0; i < a.length; i++) {
            if (Double.doubleToRawLongBits(a[i]) != Double.doubleToRawLongBits(b[i].value())) return false;
        }
        return a.length == b.length;
    }

    // Given plain calls with int, double and float arguments, when they are compiled and run, then
    // they compile without a cast, return the plain types and give the same bits as the uncertain value.
    private static void plainCalls() {
        double[] d = Frame.fefUniform(-10.0, 4.0);
        float[] f = Frame.fefUniform(-10.0f, 4.0f);
        float[] i = Frame.fefUniform(-10, 4);
        float[] g = Frame.frameLocalStiffness(1f, 2f, 3f, 4f);
        double[] h = Frame.frameLocalStiffness(1.0, 2.0, 3.0, 4.0);
        check(d.length == 6 && f.length == 6 && g.length == 36 && h.length == 36, "plain lengths");
        check(i.length == 6, "int literals pick a plain overload");
        Uncertain[] u = Frame.fefUniform(Measured.exact(-10.0), Measured.exact(4.0));
        check(sameBits(d, u), "uncertain value has the bits of the plain result");
        for (Uncertain one : u) check(one.stdDev() == 0.0, "exact inputs give std_dev 0");
        Uncertain[] k = Frame.frameLocalStiffness(new Measured(1.0, 0.1), new Measured(2.0, 0.2),
            new Measured(3.0, 0.3), new Measured(4.0, 0.4));
        check(sameBits(h, k), "frameLocalStiffness bits");
    }

    // Given the reference table, when the propagate methods run, then each derivative agrees with it.
    private static void reference() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] f = line.split("\t");
            double[] x = Arrays.stream(f[1].split(",")).mapToDouble(Double::parseDouble).toArray();
            int output = Integer.parseInt(f[2]);
            int input = Integer.parseInt(f[3]);
            double want = Double.parseDouble(f[4]);
            Method m = Frame.class.getMethod(camel(f[0]) + "Propagate", double[].class, double[].class, double[].class);
            Uncertain[] r;
            try {
                r = (Uncertain[]) m.invoke(null, x, new double[x.length], null);
            } catch (InvocationTargetException e) {
                throw new AssertionError(f[0] + ": " + e.getCause(), e.getCause());
            }
            double got = r[output].gradient()[input];
            boolean ok = want == 0.0 ? Math.abs(got) <= 1e-12 : Math.abs((got - want) / want) <= 1e-9;
            check(ok, f[0] + " " + Arrays.toString(x) + " out " + output + " in " + input + ": " + got + " vs " + want);
            rows++;
        }
        check(rows > 500, "reference rows: " + rows);
    }

    // Given linked inputs, when the correlation matrix is given, then the variance is the sum of
    // g[i] g[j] u[i] u[j] r[i][j]; and the identity matrix equals no matrix.
    private static void correlation() {
        double[] v = {-10.0, 4.0};
        double[] u = {0.5, 0.25};
        double[] r = {1.0, 0.5, 0.5, 1.0};
        Uncertain[] linked = Frame.fefUniformPropagate(v, u, r);
        Uncertain[] plain = Frame.fefUniformPropagate(v, u, null);
        Uncertain[] identity = Frame.fefUniformPropagate(v, u, new double[] {1, 0, 0, 1});
        for (int o = 0; o < 6; o++) {
            double[] g = linked[o].gradient();
            double var = 0;
            double vi = 0;
            for (int i = 0; i < 2; i++) {
                vi += g[i] * g[i] * u[i] * u[i];
                for (int j = 0; j < 2; j++) var += g[i] * g[j] * u[i] * u[j] * r[i * 2 + j];
            }
            check(Math.abs(linked[o].stdDev() - Math.sqrt(var)) <= 1e-12 * (1 + Math.sqrt(var)), "linked std_dev " + o);
            check(Math.abs(plain[o].stdDev() - Math.sqrt(vi)) <= 1e-12 * (1 + Math.sqrt(vi)), "independent std_dev " + o);
            check(plain[o].stdDev() == identity[o].stdDev(), "identity matrix");
        }
        try {
            Frame.fefUniformPropagate(v, u, new double[] {1.0, 0.5, 0.2, 1.0});
            check(false, "unsymmetric matrix accepted");
        } catch (FrameException e) {
            check(e.kind == FrameException.Kind.BAD_CORRELATION, "bad correlation kind " + e.kind);
        }
    }

    // Given a bad std_dev, when it is made or passed, then the exception names std_dev.
    private static void badStdDev() {
        for (double bad : new double[] {-1.0, Double.NaN, Double.POSITIVE_INFINITY}) {
            try {
                new Measured(1.0, bad);
                check(false, "bad std_dev accepted: " + bad);
            } catch (FrameException e) {
                check(e.kind == FrameException.Kind.BAD_STD_DEV && e.field.equals("std_dev")
                    && e.getMessage().contains("std_dev"), "constructor error " + e);
            }
            try {
                Frame.fefUniformPropagate(new double[] {-10.0, 4.0}, new double[] {0.0, bad}, null);
                check(false, "propagate accepted a bad std_dev");
            } catch (FrameException e) {
                check(e.kind == FrameException.Kind.BAD_STD_DEV && e.getMessage().contains("std_dev")
                    && e.field.equals("l"), "propagate error " + e);
            }
        }
    }

    // Given an input that the C function rejects, when the method runs, then the exception names the
    // reason and the input; near the limit the result is complete and has a near_limit warning.
    private static void errorsAndWarnings() {
        try {
            Frame.fefUniform(Measured.exact(-10.0), Measured.exact(0.0));
            check(false, "length 0 accepted");
        } catch (FrameException e) {
            check(e.kind == FrameException.Kind.INVALID_INPUT && e.field.equals("l") && !e.reason.isBlank(), "plain error " + e);
        }
        Uncertain[] r = Frame.fefUniform(Measured.exact(-10.0), new Measured(4.0, 3.0));
        check(r.length == 6, "outputs");
        boolean any = false;
        for (Uncertain one : r) {
            check(one.isAvailable() && one.stdDev() >= 0, "available with std_dev");
            if (!one.warnings().isEmpty()) {
                any = true;
                check(one.warnings().contains("near_limit: l"), "warning names the input: " + one.warnings());
                check(one.toString().contains("near_limit: l"), "toString shows the warning");
            }
        }
        check(any, "near_limit warning is never silent");
        Uncertain[] far = Frame.fefUniform(Measured.exact(-10.0), new Measured(4.0, 0.1));
        for (Uncertain one : far) check(one.warnings().isEmpty(), "no warning far from the limit");
    }

    // Given an unavailable output, when it is read, then the exception carries the reason.
    private static void unavailable() {
        Uncertain u = new Uncertain(Double.NaN, Double.NaN, new double[2], List.of(), "jump at x = a");
        check(!u.isAvailable() && u.toString().contains("jump at x = a"), "unavailable state");
        try {
            u.value();
            check(false, "value of an unavailable output");
        } catch (FrameException e) {
            check(e.kind == FrameException.Kind.UNAVAILABLE && e.reason.equals("jump at x = a"), "unavailable error");
        }
    }

    // Given the released function, when the release code is passed, then it keeps the plain bits.
    private static void released() {
        List<Double> sums = new ArrayList<>();
        for (int release = 0; release < 4; release++) {
            double[] plain = Frame.releasedLocalStiffness(200.0, 5.0, 8.0, 3.0, release);
            Uncertain[] u = Frame.releasedLocalStiffness(Measured.exact(200.0), Measured.exact(5.0),
                Measured.exact(8.0), Measured.exact(3.0), release);
            check(sameBits(plain, u), "released bits " + release);
            sums.add(plain[0]);
        }
        check(sums.size() == 4, "four release codes");
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws Exception on a failure
     */
    public static void main(String[] args) throws Exception {
        Locale.setDefault(Locale.ROOT);
        plainCalls();
        reference();
        correlation();
        badStdDev();
        errorsAndWarnings();
        unavailable();
        released();
        System.out.println("JAVA UNCERTAIN GREEN");
    }
}

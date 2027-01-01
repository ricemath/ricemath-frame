package com.ricemath.frame;

import java.lang.reflect.Array;
import java.lang.reflect.Constructor;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Plain Java acceptance tests; run from the repository root. */
public final class FrameTest {
    private FrameTest() { }
    private static final Pattern PROTO = Pattern.compile("(?:int32_t|const char \\*)\\s*rm_frame_(\\w+)\\(([^;]+)\\);");
    private static final Pattern PARAM = Pattern.compile("(?:const )?(\\w+)\\s*(\\*\\s*)?(\\w+)(?:\\[(\\d+)\\])?");
    private record Parameter(String type, String name, boolean pointer, int width) { }
    private record Function(String name, List<Parameter> params, Method method, boolean returned) { }
    private static String camel(String name) {
        String[] words = name.split("_");
        StringBuilder out = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) out.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        return out.toString();
    }
    private static String className(String name) {
        if (name.equals("rm_frame_frame")) return "FrameModel";
        String value = camel(name.replace("rm_frame_", ""));
        return Character.toUpperCase(value.charAt(0)) + value.substring(1);
    }
    private static Class<?> type(Parameter p) throws ClassNotFoundException {
        Class<?> base = switch (p.type()) {
            case "double" -> double.class;
            case "float" -> float.class;
            case "size_t" -> long.class;
            case "int32_t" -> int.class;
            default -> Class.forName("com.ricemath.frame.Frame$" + className(p.type()));
        };
        return p.pointer() && !p.type().startsWith("rm_frame_") ? base.arrayType() : base;
    }
    private static boolean deferredNumberForm(String name, java.util.Set<String> names) {
        for (String suffix : List.of("_ratio", "_i64")) {
            if (name.endsWith(suffix)) {
                check(names.contains(name.substring(0, name.length() - suffix.length())),
                    "number form has no plain function: " + name);
                return true;
            }
        }
        return false;
    }
    // Given number form names, when deferred, then only ratio/i64 names with a plain function qualify.
    private static void numberFormCoverage() {
        var names = java.util.Set.of("fef_uniform", "fef_uniform_ratio", "fef_uniform_i64");
        check(deferredNumberForm("fef_uniform_ratio", names), "ratio form");
        check(deferredNumberForm("fef_uniform_i64", names), "integer form");
        check(!deferredNumberForm("fef_uniform_f32", names), "float coverage must stay enabled");
        check(!deferredNumberForm("fef_uniform", names), "plain coverage must stay enabled");
        check(!deferredNumberForm("unknown", names), "unknown coverage must stay enabled");
        for (String name : List.of("unknown_ratio", "unknown_i64")) {
            boolean rejected = false;
            try { deferredNumberForm(name, names); }
            catch (AssertionError expected) { rejected = true; }
            check(rejected, "orphan number form must fail: " + name);
        }
    }
    // Given the header, when coverage runs, then each signature has a method or a documented form deferral.
    private static Map<String, Function> coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_frame.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Map<String, Function> functions = new HashMap<>();
        java.util.Set<String> names = new java.util.HashSet<>();
        Matcher declarations = PROTO.matcher(header);
        while (declarations.find()) names.add(declarations.group(1));
        int deferred = 0;
        Matcher match = PROTO.matcher(header);
        while (match.find()) {
            String name = match.group(1);
            if (deferredNumberForm(name, names)) {
                check(readme.contains("the forms of this language come with its own task"),
                    "README lacks the number forms deferral reason");
                deferred++;
                continue;
            }
            if (List.of("version", "error_kind", "error_kind_name").contains(name)) {
                Frame.class.getMethod(camel(name), name.equals("version") ? new Class<?>[0] : new Class<?>[] {int.class});
                continue;
            }
            List<Parameter> params = new ArrayList<>();
            List<Class<?>> types = new ArrayList<>();
            boolean returned = false;
            for (String raw : match.group(2).split(",")) {
                raw = raw.strip();
                if (raw.equals("rm_frame_error_detail *detail")) continue;
                raw = raw.replaceAll("(double|float) \\(\\*(\\w+)\\)\\[(\\d+)\\]", "$1 *$2[$3]");
                Matcher p = PARAM.matcher(raw);
                check(p.matches(), "unrecognized header argument: " + raw);
                Parameter param = new Parameter(p.group(1), p.group(3), p.group(2) != null || p.group(4) != null,
                    p.group(4) == null || name.startsWith("member_end_forces") ? 0 : Integer.parseInt(p.group(4)));
                params.add(param);
                if (param.name().equals("out") && (param.width() != 0 || param.type().equals("size_t") || name.startsWith("frame3d_amplify"))) returned = true;
                else types.add(type(param));
            }
            String methodName = camel(name.equals("check_slices_f32") ? name : name.replaceFirst("_f32$", ""));
            Method method = Frame.class.getMethod(methodName, types.toArray(Class<?>[]::new));
            check(readme.contains("`" + methodName + "("), "README lacks " + methodName);
            functions.put(name, new Function(name, params, method, returned));
        }
        check(functions.size() > 100, "header parsing missed functions");
        check(Frame.version().matches("\\d+\\.\\d+\\.\\d+.*"), "version");
        check(Frame.errorKind(0) == FrameException.Kind.OK, "success kind");
        check(Frame.errorKind(257) == FrameException.Kind.INVALID_INPUT, "kind");
        check(Frame.errorKindName(257).equals("invalid_input"), "kind name");
        check(readme.contains("## Example") && readme.contains("## Errors") && readme.contains("## Release notes")
            && readme.contains("3.0") && readme.contains("<!-- user-page -->"), "user page requirements");
        System.out.println("coverage: " + (functions.size() + 3) + " C functions; " + deferred + " number forms deferred");
        return functions;
    }
    private static Object number(double x, Class<?> type) {
        if (type == double.class) return Double.valueOf(x);
        if (type == float.class) return Float.valueOf((float)x);
        if (type == long.class) return Long.valueOf((long)x);
        if (type == int.class) return Integer.valueOf((int)x);
        throw new AssertionError(type);
    }
    private static Object array(double[] a, boolean single) {
        if (!single) return a;
        float[] result = new float[a.length];
        for (int i = 0; i < a.length; i++) result[i] = (float)a[i];
        return result;
    }
    private static double at(Object a, int i) { return ((Number)Array.get(a, i)).doubleValue(); }
    private static double[] slice(double[] a, int start, int n) { return Arrays.copyOfRange(a, start, start + n); }
    private static Object invoke(Method method, Object... args) throws Exception {
        try { return method.invoke(null, args); }
        catch (InvocationTargetException e) {
            if (e.getCause() instanceof FrameException error) throw error;
            if (e.getCause() instanceof Exception error) throw error;
            throw new AssertionError(e.getCause());
        }
    }
    private static double scalar(Function f, double[] a, boolean single) throws Exception {
        if (f.name().startsWith("released_fixed_end")) {
            a = new double[] {a[0], a[1], a[3], a[4], a[5], a[6], a[7], a[8], a[2]};
        }
        List<Object> args = new ArrayList<>();
        int cursor = 1;
        for (Parameter p : f.params()) {
            if (p.name().equals("out")) continue;
            if (p.width() != 0) {
                args.add(array(slice(a, cursor, p.width()), single));
                cursor += p.width();
            } else args.add(number(a[cursor++], type(p)));
        }
        check(cursor == a.length, "unused fixture inputs: " + f.name());
        return at(invoke(f.method(), args.toArray()), (int)a[0]);
    }
    private static Object record(String name, boolean single, Object... args) throws Exception {
        Class<?> cls = Class.forName("com.ricemath.frame.Frame$" + name + (single ? "F32" : ""));
        Constructor<?> constructor = cls.getConstructors()[0];
        Class<?>[] types = constructor.getParameterTypes();
        for (int i = 0; i < args.length; i++) {
            if (args[i] instanceof Number n) args[i] = number(n.doubleValue(), types[i]);
            if (args[i] instanceof double[] a) args[i] = array(a, single);
        }
        return constructor.newInstance(args);
    }
    private static Object records(String name, boolean single, List<Object> values) throws Exception {
        Class<?> cls = Class.forName("com.ricemath.frame.Frame$" + name + (single ? "F32" : ""));
        return values.toArray(n -> (Object[])Array.newInstance(cls, n));
    }
    private static double model(Function f, double[] a, boolean single) throws Exception {
        boolean truss = f.name().startsWith("truss") || f.name().startsWith("bar_");
        int nn=(int)a[2], nm=(int)a[3], ns=(int)a[4], nl=(int)a[5], nml=truss ? 0 : (int)a[6];
        int pos = truss ? 6 : 7;
        double[] nodes = slice(a, pos, nn * 2); pos += nn * 2;
        List<Object> elements = new ArrayList<>(), supports = new ArrayList<>(), loads = new ArrayList<>(), memberLoads = new ArrayList<>();
        for (int i = 0; i < nm; i++) {
            elements.add(truss ? record("Bar", single, a[pos], a[pos+1], a[pos+2], a[pos+3])
                : record("Member", single, a[pos], a[pos+1], a[pos+2], a[pos+3], a[pos+4], a[pos+5]));
            pos += truss ? 4 : 6;
        }
        for (int i = 0; i < ns; i++) {
            int[] fix = {(int)a[pos+1], (int)a[pos+2], truss ? 0 : (int)a[pos+3]};
            double[] spring = {a[pos+(truss ? 3 : 4)], a[pos+(truss ? 4 : 5)], truss ? 0 : a[pos+6]};
            supports.add(record("Support", single, a[pos], fix, spring)); pos += truss ? 5 : 7;
        }
        for (int i = 0; i < nl; i++) {
            loads.add(record("NodalLoad", single, a[pos], new double[] {a[pos+1], a[pos+2], truss ? 0 : a[pos+3]}));
            pos += truss ? 3 : 4;
        }
        for (int i = 0; i < nml; i++) {
            memberLoads.add(record("MemberLoad", single, a[pos], slice(a, pos+1, 6))); pos += 7;
        }
        Object model = truss ? record("Truss", single, nodes, records("Bar", single, elements), records("Support", single, supports), records("NodalLoad", single, loads))
            : record(single ? "Frame" : "FrameModel", single, nodes, records("Member", single, elements), records("Support", single, supports), records("NodalLoad", single, loads), records("MemberLoad", single, memberLoads));
        int n = nn * (truss ? 2 : 3);
        Object work=array(new double[n*(n+1)], single), disp=array(new double[n], single), react=array(new double[n], single);
        String solveName = truss ? "trussSolve" : "frameSolve";
        invoke(Frame.class.getMethod(truss ? "trussCheck" : "frameCheck", model.getClass()), model);
        invoke(Frame.class.getMethod(solveName, model.getClass(), work.getClass(), long.class, disp.getClass(), long.class, react.getClass(), long.class),
            model, work, (long)Array.getLength(work), disp, (long)n, react, (long)n);
        int kind=(int)a[0], index=(int)a[1];
        if (kind < 2) return at(kind == 0 ? disp : react, index);
        Object out=array(new double[nm*(truss ? 1 : 6)], single);
        invoke(f.method(), model, disp, (long)n, out, (long)nm);
        return at(out, index);
    }
    // Given generated fixtures, when Java replays both precisions, then O and X tolerances hold.
    private static void replay(Map<String, Function> functions, boolean single) throws Exception {
        int count=0, errors=0;
        Path path=Path.of(single ? "tests/fixtures/values_f32.tsv" : "tests/fixtures/values.tsv");
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] row=line.split("\\t", -1);
            double[] args=Arrays.stream(row[1].split(",")).mapToDouble(s -> Double.parseDouble(s.replace("inf", "Infinity").replace("nan", "NaN"))).toArray();
            Function f=functions.get(row[0]+(single ? "_f32" : ""));
            check(f != null, "missing replay function " + row[0]);
            try {
                double got = row[0].matches("truss_solve|frame_solve|bar_forces|member_end_forces") ? model(f,args,single) : scalar(f,args,single);
                check(row[2].equals("-"), "expected error " + line);
                double expected=Double.parseDouble(row[3]), scale=Double.parseDouble(row[4]), k=Double.parseDouble(row[5]);
                double bound=k*((single ? Math.scalb(1.0,-23) : Math.scalb(1.0,-52))*scale+(single ? Float.MIN_NORMAL : Double.MIN_NORMAL));
                check(Math.abs(got-expected) <= bound, row[0]+" got "+got+" expected "+expected+" bound "+bound);
                if (!row[6].equals("-")) {
                    double x=Double.parseDouble(row[6]);
                    check(Math.abs(got-x)<=bound+Math.abs(x-expected), "route X " + line);
                }
            } catch (FrameException e) {
                String want=row[2];
                check(!want.equals("-"), "unexpected error " + e + " for " + line);
                check(want.startsWith("InvalidInput") ? e.kind==FrameException.Kind.INVALID_INPUT :
                    want.equals("Unstable") ? e.kind==FrameException.Kind.UNSTABLE : e.kind==FrameException.Kind.NO_VALUE, "wrong error " + e);
                if (want.startsWith("InvalidInput:")) check(e.field.equals(want.substring(13)), "error field " + e.field + " expected " + want);
                errors++;
            }
            count++;
        }
        check(count > 2000 && errors > 0, "replay row count");
        System.out.println("replay " + (single ? "f32" : "f64") + ": " + count + " rows, " + errors + " errors");
    }
    // Given rejected inputs, when called, then detailed Java errors leave this process running.
    private static void errors() {
        try { Frame.fefUniform(1.0, -1.0); throw new AssertionError("missing error"); }
        catch (FrameException e) {
            check(e.kind==FrameException.Kind.INVALID_INPUT && e.field.equals("l") && !e.reason.isBlank(), "error fields");
            check(e.code != 0 && e.getMessage().contains(e.kind.toString()) && e.getMessage().contains(e.field), "error message");
        }
        try { Frame.frameGlobalStiffness(1, 1, 1, new double[1], new double[2]); throw new AssertionError("short vector"); }
        catch (IllegalArgumentException expected) { check(expected.getMessage().contains("start"), "length error"); }
        double[] b={1};
        try { Frame.ldltSolve(new double[1], 10, b, 1); throw new AssertionError("oversized slice"); }
        catch (IllegalArgumentException expected) { check(b[0]==1, "error changed output"); }
        check(Frame.workLen(3)==12, "work length");
        check(Frame.checkSlices(3,12,3,3)==3, "slice lengths");
        check(Frame.checkSlicesF32(3,12,3,3)==3, "slice lengths f32");
    }
    // Given four callers, when native calls run concurrently, then results and error details stay separate.
    private static void threads() throws Exception {
        try (var pool=Executors.newFixedThreadPool(4)) {
            List<Future<?>> jobs=new ArrayList<>();
            for (int thread=0; thread<4; thread++) {
                final int id=thread;
                jobs.add(pool.submit(() -> {
                    for (int i=0; i<100; i++) {
                        check(Frame.fefUniform(-(id+1.0), 2.0)[1]==id+1.0, "thread output");
                        try {
                            Frame.frameLocalStiffness(id==0 ? -1.0 : 1.0, id==1 ? -1.0 : 1.0,
                                id==2 ? -1.0 : 1.0, id==3 ? -1.0 : 1.0);
                            throw new AssertionError("missing concurrent error");
                        } catch (FrameException e) {
                            check(e.field.equals(new String[] {"e","a","i","l"}[id]), "thread error detail");
                        }
                    }
                }));
            }
            for (Future<?> job : jobs) job.get();
        }
        System.out.println("threads: 4 passed");
    }
    private static void check(boolean condition, String message) { if (!condition) throw new AssertionError(message); }
    /** Run all criteria.
     * @param args unused
     * @throws Exception on a failed test
     */
    public static void main(String[] args) throws Exception {
        numberFormCoverage();
        Map<String, Function> functions=coverage();
        replay(functions,false); replay(functions,true); errors(); threads();
        System.out.println("JAVA GREEN");
    }
}

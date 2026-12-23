package com.ricemath.frame;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;

/** Loader fallback and executable user example checks, in fresh JVMs. */
public final class LoaderTest {
    private LoaderTest() { }
    private record Result(int status, String output) { }
    private static Result process(List<String> command, Map<String, String> env) throws Exception {
        ProcessBuilder builder=new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FRAME_LIB");
        builder.environment().putAll(env);
        Process process=builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("process timeout: " + command);
        }
        return new Result(process.exitValue(), new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8));
    }
    private static Result probe(String classes, Map<String,String> env, String... options) throws Exception {
        List<String> command=new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"),"bin","java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(List.of(options));
        command.addAll(List.of("-cp",classes,LoaderTest.class.getName(),"probe"));
        return process(command,env);
    }
    private static void success(Result result) {
        if (result.status()!=0 || !result.output().contains("loaded")) throw new AssertionError(result);
    }
    /** Run loader and example tests.
     * @param args native library path, or probe mode
     * @throws Exception if any check fails
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("probe")) {
            if (Frame.fefUniform(-2.0,3.0)[1]!=3.0) throw new AssertionError();
            System.out.println("loaded " + Frame.version());
            return;
        }
        String nativePath=Path.of(args[0]).toAbsolutePath().toString();
        String filename=Path.of(nativePath).getFileName().toString();
        String classes="target/java";
        success(probe(classes,Map.of("RICEMATH_FRAME_LIB","/nonexistent/library"),"-Dricemath.frame.lib="+nativePath));
        success(probe(classes,Map.of("RICEMATH_FRAME_LIB",nativePath),"-Dricemath.frame.lib=/nonexistent/library"));
        success(probe(classes,Map.of("RICEMATH_FRAME_LIB",nativePath)));
        success(probe(classes,Map.of(),"-Djava.library.path="+Path.of(nativePath).getParent()));
        Result missing=probe(classes,Map.of(),"-Dricemath.frame.lib=/nonexistent/library","-Djava.library.path=/nonexistent");
        if (missing.status()==0 || !missing.output().contains("ricemath.frame.lib") || !missing.output().contains(filename) || !missing.output().contains("for platform")) throw new AssertionError(missing);
        String jar=Path.of(System.getProperty("java.home"),"bin","jar").toString();
        Result packed=process(List.of(jar,"--create","--file","target/java-loader.jar","-C",classes,".","-C",Path.of(nativePath).getParent().toString(),filename),Map.of());
        if (packed.status()!=0) throw new AssertionError(packed);
        success(probe("target/java-loader.jar",Map.of(),"-Djava.library.path=/nonexistent"));
        String page=Files.readString(Path.of("java/README.md"));
        String source=page.split("```java\\n",2)[1].split("```",2)[0];
        String expected=page.split("```text\\n",2)[1].split("```",2)[0];
        Path dir=Path.of("target/java-example");
        Files.createDirectories(dir);
        Files.writeString(dir.resolve("Example.java"),source);
        Result compile=process(List.of(Path.of(System.getProperty("java.home"),"bin","javac").toString(),"--release","22","-Xlint:all","-Werror","-cp",classes,"-d",dir.toString(),dir.resolve("Example.java").toString()),Map.of());
        if (compile.status()!=0) throw new AssertionError(compile);
        Result example=process(List.of(Path.of(System.getProperty("java.home"),"bin","java").toString(),"--enable-native-access=ALL-UNNAMED","-Dricemath.frame.lib="+nativePath,"-cp",classes+java.io.File.pathSeparator+dir,"Example"),Map.of());
        if (example.status()!=0 || !example.output().replace("\r\n","\n").equals(expected)) throw new AssertionError(example);
        System.out.println("loader: 6 paths passed; README example passed");
    }
}

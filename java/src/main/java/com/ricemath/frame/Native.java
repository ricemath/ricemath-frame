package com.ricemath.frame;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.lang.reflect.Array;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

final class Native {
    private Native() { }
    private static final Linker LINKER = Linker.nativeLinker();
    private static final MemoryLayout SIZE = ADDRESS.byteSize() == 8 ? JAVA_LONG : JAVA_INT;
    private static final ConcurrentHashMap<String, MethodHandle> CALLS = new ConcurrentHashMap<>();
    private static final class Library {
        private static final SymbolLookup SYMBOLS = load();
    }
    // FFM access is confined here; callers enable native access explicitly.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_frame_capi");
        List<Throwable> failures = new ArrayList<>();
        for (String path : new String[] {System.getProperty("ricemath.frame.lib"),
                                        System.getenv("RICEMATH_FRAME_LIB")}) {
            if (path == null || path.isBlank()) continue;
            try {
                return SymbolLookup.libraryLookup(Path.of(path).toAbsolutePath(), Arena.global());
            } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
                failures.add(e);
            }
        }
        String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
            .replaceAll("[^a-z0-9]", "") + "-" + System.getProperty("os.arch");
        String osName = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String osKey = osName.contains("win") ? "windows" : osName.contains("mac") || osName.contains("darwin") ? "macos" : "linux";
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        String archKey = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : arch.equals("arm64") || arch.equals("aarch64") ? "aarch64" : arch;
        String jarPlatform = osKey + "-" + archKey;
        for (String resource : new String[] {"/native/" + jarPlatform + "/" + file,
                                            "/com/ricemath/frame/native/" + platform + "/" + file,
                                            "/" + file}) {
            try (InputStream in = Frame.class.getResourceAsStream(resource)) {
                if (in == null) continue;
                Path folder = Files.createTempDirectory("ricemath-frame-");
                Path extracted = folder.resolve(file);
                folder.toFile().deleteOnExit();
                extracted.toFile().deleteOnExit();
                Files.copy(in, extracted, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
                failures.add(e);
            }
        }
        try {
            System.loadLibrary("ricemath_frame_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) {
            failures.add(e);
        }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + jarPlatform
            + "; set -Dricemath.frame.lib=/path/" + file + " or RICEMATH_FRAME_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }
    static void requireCount(long n, String name) {
        if (n < 0 || (SIZE.byteSize() == 4 && n > 0xffff_ffffL)) {
            throw new IllegalArgumentException(name + " must fit size_t");
        }
    }
    static void requireLength(Object array, long n, String name) {
        if (n < 0 || Array.getLength(array) < n) {
            throw new IllegalArgumentException(name + " needs at least " + n + " entries");
        }
    }
    private static MemoryLayout scalar(char code) {
        return switch (code) {
            case 'd' -> JAVA_DOUBLE;
            case 'f' -> JAVA_FLOAT;
            case 'i' -> JAVA_INT;
            case 'z' -> SIZE;
            case 'P' -> ADDRESS;
            default -> throw new IllegalArgumentException("unknown ABI type " + code);
        };
    }
    // FFM access is confined here; callers enable native access explicitly.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, String codes, boolean string) {
        return CALLS.computeIfAbsent(name, key -> {
            MemoryLayout[] args = codes.chars().mapToObj(c -> scalar((char)c))
                .toArray(MemoryLayout[]::new);
            return LINKER.downcallHandle(Library.SYMBOLS.find("rm_frame_" + name)
                .orElseThrow(() -> new UnsatisfiedLinkError("Missing C symbol rm_frame_" + name)),
                FunctionDescriptor.of(string ? ADDRESS : JAVA_INT, args));
        });
    }
    private static Object invoke(String name, String codes, boolean string, Object... args) {
        try {
            return handle(name, codes, string).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException("C invocation failed: " + name, e);
        }
    }
    static int fixedInt(String name, int code) {
        return (int)invoke(name, "i", false, code);
    }
    // FFM access is confined here; callers enable native access explicitly.
    @SuppressWarnings("restricted")
    static String fixedString(String name, Object... args) {
        MemorySegment result = (MemorySegment)invoke(name, args.length == 0 ? "" : "i", true, args);
        return result.reinterpret(1024).getString(0);
    }
    record Struct(String codes, Object[] values) { }
    private record Encoded(Object source, MemorySegment segment) { }
    private static MemoryLayout layout(String codes) {
        List<MemoryLayout> fields = new ArrayList<>();
        long offset = 0;
        long alignment = 1;
        for (char code : codes.toCharArray()) {
            MemoryLayout field = scalar(code);
            long pad = (field.byteAlignment() - offset % field.byteAlignment()) % field.byteAlignment();
            if (pad != 0) fields.add(MemoryLayout.paddingLayout(pad));
            fields.add(field);
            offset += pad + field.byteSize();
            alignment = Math.max(alignment, field.byteAlignment());
        }
        long pad = (alignment - offset % alignment) % alignment;
        if (pad != 0) fields.add(MemoryLayout.paddingLayout(pad));
        return MemoryLayout.structLayout(fields.toArray(MemoryLayout[]::new));
    }
    private static void writeStruct(Arena arena, MemorySegment dest, Struct struct) {
        long offset = 0;
        for (int i = 0; i < struct.codes().length(); i++) {
            char code = struct.codes().charAt(i);
            MemoryLayout field = scalar(code);
            offset += (field.byteAlignment() - offset % field.byteAlignment()) % field.byteAlignment();
            Object value = struct.values()[i];
            switch (code) {
                case 'd' -> dest.set(JAVA_DOUBLE, offset, ((Number)value).doubleValue());
                case 'f' -> dest.set(JAVA_FLOAT, offset, ((Number)value).floatValue());
                case 'i' -> dest.set(JAVA_INT, offset, ((Number)value).intValue());
                case 'z' -> {
                    long n = ((Number)value).longValue();
                    requireCount(n, "model index or count");
                    if (SIZE.byteSize() == 8) dest.set(JAVA_LONG, offset, n);
                    else dest.set(JAVA_INT, offset, (int)n);
                }
                case 'P' -> dest.set(ADDRESS, offset, encode(arena, value));
                default -> throw new IllegalArgumentException("unknown field");
            }
            offset += field.byteSize();
        }
    }
    private static MemorySegment encode(Arena arena, Object value) {
        if (value instanceof double[] a) {
            MemorySegment p = arena.allocate(Math.max(8, (long)a.length * 8), 8);
            MemorySegment.copy(a, 0, p, JAVA_DOUBLE, 0, a.length);
            return p;
        }
        if (value instanceof float[] a) {
            MemorySegment p = arena.allocate(Math.max(4, (long)a.length * 4), 4);
            MemorySegment.copy(a, 0, p, JAVA_FLOAT, 0, a.length);
            return p;
        }
        if (value instanceof int[] a) {
            MemorySegment p = arena.allocate(Math.max(4, (long)a.length * 4), 4);
            MemorySegment.copy(a, 0, p, JAVA_INT, 0, a.length);
            return p;
        }
        if (value instanceof long[] a) {
            MemorySegment p = arena.allocate(Math.max(SIZE.byteSize(), a.length * SIZE.byteSize()), SIZE.byteAlignment());
            for (int i = 0; i < a.length; i++) {
                requireCount(a[i], "size_t array");
                if (SIZE.byteSize() == 8) p.setAtIndex(JAVA_LONG, i, a[i]);
                else p.setAtIndex(JAVA_INT, i, (int)a[i]);
            }
            return p;
        }
        if (value instanceof Object[] a) {
            if (a.length == 0) return arena.allocate(8, 8);
            Struct first = Models.encode(a[0]);
            MemoryLayout entry = layout(first.codes());
            MemorySegment p = arena.allocate(Math.multiplyExact(a.length, entry.byteSize()), entry.byteAlignment());
            for (int i = 0; i < a.length; i++) {
                writeStruct(arena, p.asSlice(i * entry.byteSize(), entry.byteSize()), Models.encode(a[i]));
            }
            return p;
        }
        Struct struct = Models.encode(value);
        MemorySegment p = arena.allocate(layout(struct.codes()));
        writeStruct(arena, p, struct);
        return p;
    }
    static void call(String name, String codes, Object... arguments) {
        try (Arena arena = Arena.ofConfined()) {
            List<Encoded> copies = new ArrayList<>();
            Object[] args = new Object[arguments.length + 1];
            for (int i = 0; i < arguments.length; i++) {
                Object value = arguments[i];
                if (codes.charAt(i) == 'P' && value == null) {
                    args[i] = MemorySegment.NULL;
                } else if (codes.charAt(i) == 'P') {
                    MemorySegment segment = encode(arena, value);
                    args[i] = segment;
                    copies.add(new Encoded(value, segment));
                } else if (codes.charAt(i) == 'z' && SIZE.byteSize() == 4) {
                    args[i] = ((Number)value).intValue();
                } else args[i] = value;
            }
            MemorySegment detail = arena.allocate(208, 8);
            args[arguments.length] = detail;
            int status = (int)invoke(name, codes + "P", false, args);
            if (status != 0) throw new FrameException(status, detail);
            for (Encoded copy : copies) {
                Object value = copy.source();
                MemorySegment p = copy.segment();
                if (value instanceof double[] a) MemorySegment.copy(p, JAVA_DOUBLE, 0, a, 0, a.length);
                if (value instanceof float[] a) MemorySegment.copy(p, JAVA_FLOAT, 0, a, 0, a.length);
                if (value instanceof int[] a) MemorySegment.copy(p, JAVA_INT, 0, a, 0, a.length);
                if (value instanceof long[] a) {
                    for (int i = 0; i < a.length; i++) a[i] = SIZE.byteSize() == 8
                        ? p.getAtIndex(JAVA_LONG, i) : Integer.toUnsignedLong(p.getAtIndex(JAVA_INT, i));
                }
            }
        }
    }
}

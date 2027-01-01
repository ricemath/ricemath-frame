using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Frame;

internal static class Tests
{
    internal static readonly Dictionary<string, Func<double[], double[]>> Table = new()
    {
        ["frame_local_stiffness"] = a => FrameApi.FrameLocalStiffness(a[0], a[1], a[2], a[3]),
        ["frame_global_stiffness"] = a => FrameApi.FrameGlobalStiffness(a[0], a[1], a[2], a[3..5], a[5..7]),
        ["truss_global_stiffness"] = a => FrameApi.TrussGlobalStiffness(a[0], a[1], a[2..4], a[4..6]),
        ["released_local_stiffness"] = a => FrameApi.ReleasedLocalStiffness(a[0], a[1], a[2], a[3], (Release)(int)a[4]),
        ["released_fixed_end"] = a => FrameApi.ReleasedFixedEnd(a[0], a[2..8], (Release)(int)a[1]),
        ["local_load"] = a => FrameApi.LocalLoad(a[0], a[1], a[2..4], a[4..6]),
        ["projected_load"] = a => FrameApi.ProjectedLoad(a[0], a[1..3], a[3..5]),
        ["fef_uniform"] = a => FrameApi.FefUniform(a[0], a[1]),
        ["fef_partial_uniform"] = a => FrameApi.FefPartialUniform(a[0], a[1], a[2], a[3]),
        ["fef_point"] = a => FrameApi.FefPoint(a[0], a[1], a[2]),
        ["fef_couple"] = a => FrameApi.FefCouple(a[0], a[1], a[2]),
        ["fef_linear"] = a => FrameApi.FefLinear(a[0], a[1], a[2], a[3], a[4]),
        ["fef_axial_uniform"] = a => FrameApi.FefAxialUniform(a[0], a[1]),
        ["fef_axial_point"] = a => FrameApi.FefAxialPoint(a[0], a[1], a[2]),
        ["fef_thermal"] = a => FrameApi.FefThermal(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        ["section_forces"] = a => FrameApi.SectionForces(a[0..6], a[6], a[7], a[8], a[9]),
        ["section_deflection"] = a => FrameApi.SectionDeflection(a[0..6], a[6], a[7], a[8], a[9], a[10]),
    };

    internal static readonly Dictionary<string, Func<float[], float[]>> TableF32 = new()
    {
        ["frame_local_stiffness"] = a => FrameApi.FrameLocalStiffness(a[0], a[1], a[2], a[3]),
        ["frame_global_stiffness"] = a => FrameApi.FrameGlobalStiffness(a[0], a[1], a[2], a[3..5], a[5..7]),
        ["truss_global_stiffness"] = a => FrameApi.TrussGlobalStiffness(a[0], a[1], a[2..4], a[4..6]),
        ["released_local_stiffness"] = a => FrameApi.ReleasedLocalStiffness(a[0], a[1], a[2], a[3], (Release)(int)a[4]),
        ["released_fixed_end"] = a => FrameApi.ReleasedFixedEnd(a[0], a[2..8], (Release)(int)a[1]),
        ["local_load"] = a => FrameApi.LocalLoad(a[0], a[1], a[2..4], a[4..6]),
        ["projected_load"] = a => FrameApi.ProjectedLoad(a[0], a[1..3], a[3..5]),
        ["fef_uniform"] = a => FrameApi.FefUniform(a[0], a[1]),
        ["fef_partial_uniform"] = a => FrameApi.FefPartialUniform(a[0], a[1], a[2], a[3]),
        ["fef_point"] = a => FrameApi.FefPoint(a[0], a[1], a[2]),
        ["fef_couple"] = a => FrameApi.FefCouple(a[0], a[1], a[2]),
        ["fef_linear"] = a => FrameApi.FefLinear(a[0], a[1], a[2], a[3], a[4]),
        ["fef_axial_uniform"] = a => FrameApi.FefAxialUniform(a[0], a[1]),
        ["fef_axial_point"] = a => FrameApi.FefAxialPoint(a[0], a[1], a[2]),
        ["fef_thermal"] = a => FrameApi.FefThermal(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        ["section_forces"] = a => FrameApi.SectionForces(a[0..6], a[6], a[7], a[8], a[9]),
        ["section_deflection"] = a => FrameApi.SectionDeflection(a[0..6], a[6], a[7], a[8], a[9], a[10]),
    };

    private static int failures;
    private static int checks;

    private static string root = ".";

    private static int Main(string[] args)
    {
        root = args.Length > 0 ? args[0] : ".";
        Run("header coverage", HeaderCoverage);
        Run("fixture replay f64", () => Replay("values.tsv", Table, 52, 2.2250738585072014e-308, d => d, x => x));
        Run("fixture replay f32", () => Replay("values_f32.tsv", TableF32, 23, 1.17549435e-38, d => (float)d, x => (double)x));
        Run("plain calls with double and float arguments", PlainOverloads);
        Run("uncertain replay of tests/data/uncertain_reference.tsv", UncertainReplay);
        Run("uncertain behaviour", UncertainBehaviour);
        Run("README example", ReadmeExample);
        Run("truss solve", TrussSolve);
        Run("frame solve", FrameSolve);
        Run("errors", Errors);
        Run("threads", Threads);
        Console.WriteLine($"{checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine($"ok   {name}");
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine($"FAIL {name}: {e.Message}");
        }
    }

    private static void Expect(bool ok, string message)
    {
        checks++;
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double Num(string s)
    {
        string t = s.Trim();
        return t switch
        {
            "inf" or "+inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            "nan" => double.NaN,
            _ => double.Parse(t, CultureInfo.InvariantCulture),
        };
    }

    private static string Pascal(string name) => string.Concat(name.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

    private static void HeaderCoverage()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_frame.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var exceptions = new HashSet<string> { "error_kind", "error_kind_name" };
        var methods = typeof(FrameApi).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var names = Regex.Matches(header, @"rm_frame_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Expect(names.Count > 100, $"the header lists {names.Count} functions");
        foreach (string name in names)
        {
            if (exceptions.Contains(name))
            {
                Expect(readme.Contains("rm_frame_" + name, StringComparison.Ordinal), $"{name} has no reason in csharp/README.md");
                continue;
            }

            // The ratio and i64 forms of this language come with its own task; the plain function must exist.
            if (name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
            {
                string plain = name[..name.LastIndexOf('_')];
                Expect(methods.Any(m => m.Name == Pascal(plain)) || names.Contains(plain), $"no plain function for {name}");
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string pascal = Pascal(f32 ? name[..^4] : name);
            var found = methods.Where(m => m.Name == pascal || (f32 && m.Name == pascal + "F32")).ToList();
            if (f32)
            {
                found = found.Where(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal) || p.ParameterType.Name.EndsWith("F32", StringComparison.Ordinal)) || m.Name.EndsWith("F32", StringComparison.Ordinal)).ToList();
            }

            Expect(found.Count > 0, $"no C# method for {name}");
        }
    }

    private static void Replay<T>(string file, Dictionary<string, Func<T[], T[]>> table, int bits, double tiny, Func<double, T> to, Func<T, double> from)
    {
        double eps = Math.Pow(2, -bits);
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (!table.TryGetValue(c[0], out var call))
            {
                continue;
            }

            double[] all = c[1].Split(',').Select(s => Num(s)).ToArray();
            int entry = (int)all[0];
            T[] args = all[1..].Select(to).ToArray();
            rows++;
            if (c[2] != "-")
            {
                string kind = c[2].Split(':')[0];
                var e = Assert.Throws(() => call(args));
                Expect(e.Kind.ToString() == kind, $"{c[0]}: expected {kind}, got {e.Kind}");
                continue;
            }

            double o = Num(c[3]);
            double scale = Num(c[4]);
            double k = Num(c[5]);
            double y = from(call(args)[entry]);
            double bound = k * ((eps * scale) + tiny);
            Expect(Math.Abs(y - o) <= bound, $"{c[0]} entry {entry}: {y} differs from {o} by more than {bound}");
        }

        Expect(rows > 1000, $"only {rows} rows replayed from {file}");
    }

    private static readonly Dictionary<string, Func<Measured[], Uncertain[]>> UncertainTable = new()
    {
        ["frame_local_stiffness"] = m => FrameApi.FrameLocalStiffness(m[0], m[1], m[2], m[3]),
        ["fef_uniform"] = m => FrameApi.FefUniform(m[0], m[1]),
        ["fef_partial_uniform"] = m => FrameApi.FefPartialUniform(m[0], m[1], m[2], m[3]),
        ["fef_point"] = m => FrameApi.FefPoint(m[0], m[1], m[2]),
        ["fef_couple"] = m => FrameApi.FefCouple(m[0], m[1], m[2]),
        ["fef_linear"] = m => FrameApi.FefLinear(m[0], m[1], m[2], m[3], m[4]),
        ["fef_axial_uniform"] = m => FrameApi.FefAxialUniform(m[0], m[1]),
        ["fef_axial_point"] = m => FrameApi.FefAxialPoint(m[0], m[1], m[2]),
    };

    private static void PlainOverloads()
    {
        // The calls compile without a cast: no overload became ambiguous.
        double[] d = FrameApi.FefUniform(-2.0, 3.0);
        float[] f = FrameApi.FefUniform(-2.0f, 3.0f);
        double[] n = FrameApi.FefUniform(-2.0, 3.0);
        double[] mixed = FrameApi.FefUniform(-2.0f, 3.0);
        Expect(d.Length == 6 && f.Length == 6 && n.Length == 6 && mixed.Length == 6, "plain result length");
        Expect(BitConverter.DoubleToInt64Bits(d[2]) == BitConverter.DoubleToInt64Bits(n[2]), "repeated call changes the bits");
        Expect(BitConverter.DoubleToInt64Bits(d[2]) == BitConverter.DoubleToInt64Bits(FrameApi.FefUniform(Measured.Exact(-2.0), Measured.Exact(3.0))[2].Value), "uncertain value has other bits");
        double[] k = FrameApi.ReleasedLocalStiffness(1.0, 1.0, 1.0, 1.0, Release.Neither);
        Expect(k.Length == 36, "released length");
    }

    private static void UncertainReplay()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            string[] c = line.Split('\t');
            double[] x = c[1].Split(',').Select(Num).ToArray();
            int o = int.Parse(c[2], CultureInfo.InvariantCulture);
            int i = int.Parse(c[3], CultureInfo.InvariantCulture);
            double want = Num(c[4]);
            var result = UncertainTable[c[0]](x.Select(Measured.Exact).ToArray());
            double[] plain = Table[c[0]](x);
            Expect(BitConverter.DoubleToInt64Bits(result[o].Value) == BitConverter.DoubleToInt64Bits(plain[o]), $"{c[0]} output {o}: value bits differ from the plain call");
            Expect(result[o].StdDev == 0.0, $"{c[0]}: std_dev of exact inputs is not 0");
            double got = result[o].Gradient[i];
            bool ok = want == 0.0 ? Math.Abs(got) <= 1e-12 : Math.Abs((got - want) / want) <= 1e-9;
            Expect(ok, $"{c[0]} output {o} input {i}: {got} vs {want}");
            rows++;
        }

        Expect(rows > 500, $"only {rows} rows replayed");
    }

    private static void UncertainBehaviour()
    {
        // std_dev = sqrt(sum (g u)^2) for independent inputs; fef_uniform output 1 is w l / 2 ... use the gradient.
        var r = FrameApi.FefUniform(new Measured(3.5, 0.1), new Measured(7.25, 0.2));
        double[] g = r[2].Gradient;
        double want = Math.Sqrt(Math.Pow(g[0] * 0.1, 2) + Math.Pow(g[1] * 0.2, 2));
        Expect(Math.Abs(r[2].StdDev - want) <= 1e-12 * want, "independent std_dev");
        // A correlation matrix: the variance has the cross term.
        var linked = FrameApi.FefUniformPropagate(new[] { 3.5, 7.25 }, new[] { 0.1, 0.2 }, new[] { 1.0, 0.5, 0.5, 1.0 });
        double var2 = Math.Pow(g[0] * 0.1, 2) + Math.Pow(g[1] * 0.2, 2) + (2 * g[0] * g[1] * 0.1 * 0.2 * 0.5);
        Expect(Math.Abs(linked[2].StdDev - Math.Sqrt(var2)) <= 1e-12 * Math.Sqrt(var2), "linked std_dev");
        // near_limit: l = 4 with std_dev 2.5 leaves the range (l > 0).
        var warn = FrameApi.FefUniform(Measured.Exact(3.0), new Measured(4.0, 2.5));
        Expect(warn[2].Warnings.Count == 1 && warn[2].Warnings[0] == "near_limit: l", "near_limit warning");
        Expect(warn[2].ToString().Contains("(warning: near_limit: l)", StringComparison.Ordinal), "ToString shows the warning");
        Expect(warn[2].IsAvailable, "available");
        // Errors: a bad std_dev names std_dev; the nominal value outside the range is an error as in the plain call.
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var e = Assert.Throws(() => FrameApi.FefUniform(Measured.Exact(3.0), new Measured(4.0, bad)));
            Expect(e.Kind == ErrorKind.BadStdDev, $"bad std_dev kind {e.Kind}");
            Expect(e.Message.Contains("std_dev", StringComparison.Ordinal) || e.Field.Contains("std_dev", StringComparison.Ordinal), $"message does not name std_dev: {e.Message}");
            Assert.Throws(() => new Measured(1.0, bad).Check());
        }

        var range = Assert.Throws(() => FrameApi.FefUniform(Measured.Exact(1.0), new Measured(-1.0, 0.1)));
        Expect(range.Kind == ErrorKind.InvalidInput, "nominal outside the range");
        var corr = Assert.Throws(() => FrameApi.FefUniformPropagate(new[] { 1.0, 1.0 }, new[] { 0.1, 0.1 }, new[] { 1.0, 2.0, 2.0, 1.0 }));
        Expect(corr.Kind == ErrorKind.BadCorrelation, $"correlation kind {corr.Kind}");
        // An unavailable output throws on read; IsAvailable tests it.
        var build = typeof(Uncertain).Assembly.GetType("RiceMath.Frame.UncertainCore")!.GetMethod("Build", BindingFlags.NonPublic | BindingFlags.Static)!;
        var gone = ((Uncertain[])build.Invoke(null, new object[] { new[] { "x" }, new[] { double.NaN }, new[] { double.NaN }, new[] { 2 + 256 }, new[] { 0.0 } })!)[0];
        Expect(!gone.IsAvailable && gone.UnavailableReason is not null, "unavailable flag");
        Expect(Assert.Throws(() => _ = gone.Value).Kind == ErrorKind.Unavailable, "unavailable kind");
        Expect(gone.ToString().StartsWith("unavailable", StringComparison.Ordinal), "unavailable text");
    }

    private static void ReadmeExample()
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var r = FrameApi.FefUniform(new Measured(-2.0, 0.1), Measured.Exact(3.0));
        var w = FrameApi.FefUniform(Measured.Exact(3.0), new Measured(4.0, 2.5));
        string actual = string.Join("\n", string.Join(", ", r.Take(3)), w[2].ToString());
        string marker = "<!-- uncertain-output -->\n```text\n";
        int start = readme.IndexOf(marker, StringComparison.Ordinal);
        Expect(start >= 0, "README has no uncertain output block");
        start += marker.Length;
        string page = readme[start..readme.IndexOf("\n```", start, StringComparison.Ordinal)];
        Expect(page == actual, $"README output differs: '{page}' vs '{actual}'");
        Expect(readme.Contains("Plain calls do not change.", StringComparison.Ordinal), "README lacks the sentence");
    }

    private static void TrussSolve()
    {
        double e = 200e6, a = 0.01, l = 4.0, p = 10.0;
        var model = new TrussModel(
            new double[,] { { 0, 0 }, { l, 0 } },
            new[] { new Bar(0, 1, e, a) },
            new[] { new Support(0, true, true, false, 0, 0, 0), new Support(1, false, true, false, 0, 0, 0) },
            new[] { new NodalLoad(1, p, 0, 0) });
        FrameApi.TrussCheck(model);
        var work = new double[FrameApi.WorkLen(4)];
        var disp = new double[4];
        var react = new double[4];
        FrameApi.TrussSolve(model, work, disp, react);
        double expected = p * l / (e * a);
        Expect(Math.Abs(disp[2] - expected) <= 1e-12 * expected, $"tip movement {disp[2]} is not {expected}");
        Expect(Math.Abs(react[0] + p) <= 1e-9, $"reaction {react[0]} is not {-p}");
        var forces = new double[1];
        FrameApi.BarForces(model, disp, forces);
        Expect(Math.Abs(forces[0] - p) <= 1e-9, $"bar force {forces[0]} is not {p}");
    }

    private static void FrameSolve()
    {
        double e = 200e6, a = 0.01, i = 8e-5, l = 4.0, p = 5.0;
        var model = new FrameModel(
            new double[,] { { 0, 0 }, { l, 0 } },
            new[] { new Member(0, 1, e, a, i, Release.Neither) },
            new[] { new Support(0, true, true, true, 0, 0, 0) },
            new[] { new NodalLoad(1, 0, -p, 0) },
            Array.Empty<MemberLoad>());
        FrameApi.FrameCheck(model);
        var work = new double[FrameApi.WorkLen(6)];
        var disp = new double[6];
        var react = new double[6];
        FrameApi.FrameSolve(model, work, disp, react);
        double expected = -p * l * l * l / (3 * e * i);
        Expect(Math.Abs(disp[4] - expected) <= 1e-9 * Math.Abs(expected), $"tip deflection {disp[4]} is not {expected}");
        var ends = new double[6];
        FrameApi.MemberEndForces(model, disp, ends);
        Expect(Math.Abs(ends[4] + p) <= 1e-9, $"end shear {ends[4]} is not {-p}");
    }

    private static void Errors()
    {
        var e = Assert.Throws(() => FrameApi.FrameLocalStiffness(-1.0, 1.0, 1.0, 1.0));
        Expect(e.Kind == ErrorKind.InvalidInput, $"kind {e.Kind}");
        Expect(e.Field == "e", $"field '{e.Field}'");
        Expect(e.Reason.Length > 0 && e.Message.Contains("InvalidInput", StringComparison.Ordinal), "message");
        var g = Assert.Throws(() => FrameApi.FrameLocalStiffness(1.0f, 1.0f, 1.0f, 0.0f));
        Expect(g.Kind == ErrorKind.InvalidInput, "f32 kind");
        Expect(FrameApi.Version().Length > 0, "version");
    }

    private static void Threads()
    {
        var bad = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int n = 0; n < 500; n++)
            {
                double l = 1.0 + t;
                var k = FrameApi.FrameLocalStiffness(200.0, 1.0, 3.0, l);
                if (Math.Abs(k[0] - (200.0 / l)) > 1e-9)
                {
                    lock (bad)
                    {
                        bad.Add($"thread {t}: {k[0]}");
                    }
                }

                try
                {
                    FrameApi.FrameLocalStiffness(-1.0, 1.0, 1.0, 1.0);
                    lock (bad)
                    {
                        bad.Add($"thread {t}: no error");
                    }
                }
                catch (FrameException)
                {
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Expect(bad.Count == 0, string.Join("; ", bad.Take(3)));
    }
}

internal static class Assert
{
    public static FrameException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (FrameException e)
        {
            return e;
        }

        throw new InvalidOperationException("no FrameException was thrown");
    }
}

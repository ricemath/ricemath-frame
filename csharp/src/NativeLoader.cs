using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Frame;

internal static unsafe partial class Native
{
    /// <summary>The name of the environment variable that names the library file.</summary>
    internal const string EnvironmentVariable = "RICEMATH_FRAME_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>Gets the file name of the C library on this system.</summary>
    internal static string ExpectedFileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_frame_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_frame_capi.dylib" : "libricemath_frame_capi.so";
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrWhiteSpace(file) && NativeLibrary.TryLoad(Path.GetFullPath(file), out nint fromVariable))
        {
            return fromVariable;
        }

        string expected = ExpectedFileName();
        string rid = RuntimeInformation.RuntimeIdentifier;
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        foreach (string dir in new[] { Path.GetDirectoryName(assembly.Location) ?? string.Empty, AppContext.BaseDirectory })
        {
            foreach (string sub in new[] { Path.Combine("runtimes", $"{os}-{arch}", "native"), Path.Combine("runtimes", rid, "native"), string.Empty })
            {
                string candidate = Path.Combine(dir, sub, expected);
                if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint fromPackage))
                {
                    return fromPackage;
                }
            }
        }

        if (NativeLibrary.TryLoad(Lib, assembly, path, out nint fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"The C library of ricemath-frame was not found. Set the environment variable {EnvironmentVariable} to the file {expected}, or put that file in the runtimes folder of the package.");
    }
}

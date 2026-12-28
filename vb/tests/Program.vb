Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Frame

' A plain test program: no test package. It runs from Visual Basic one function of each form
' of the C# class and compares with the data that the C# tests replay.
Module Program
    Private failures As Integer
    Private checks As Integer
    Private root As String = "."

    Function Main(args As String()) As Integer
        If args.Length > 0 Then root = args(0)
        Run("numbers only (fef_uniform, f64 replay)", AddressOf ReplayNumbers)
        Run("Single (frame_local_stiffness, f32 replay)", AddressOf ReplaySingle)
        Run("array (frame_global_stiffness, f64 replay)", AddressOf ReplayArray)
        Run("record and structure (frame solve)", AddressOf SolveRecord)
        Run("measured number (uncertain replay)", AddressOf ReplayMeasured)
        Run("rejected input (kind and field)", AddressOf Rejected)
        Run("page function names exist in the assembly", AddressOf PageNames)
        Console.WriteLine($"{checks} checks, {failures} failures")
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine($"ok   {name}")
        Catch ex As Exception
            failures += 1
            Console.WriteLine($"FAIL {name}: {ex.Message}")
        End Try
    End Sub

    Private Sub Expect(ok As Boolean, message As String)
        checks += 1
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Num(s As String) As Double
        Dim t As String = s.Trim()
        Select Case t
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case "nan" : Return Double.NaN
            Case Else : Return Double.Parse(t, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' Replay the rows of one function of a fixture file, at the tolerance of the C# test.
    Private Function Replay(fileName As String, fn As String, bits As Integer, tiny As Double,
                            call64 As Func(Of Double(), Double())) As Integer
        Dim eps As Double = Math.Pow(2, -bits)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "fixtures", fileName))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(0) <> fn Then Continue For
            Dim all As Double() = c(1).Split(","c).Select(Function(s) Num(s)).ToArray()
            Dim entry As Integer = CInt(all(0))
            Dim args As Double() = all.Skip(1).ToArray()
            rows += 1
            If c(2) <> "-" Then
                Dim kind As String = c(2).Split(":"c)(0)
                Dim got As FrameException = Nothing
                Try
                    call64(args)
                Catch ex As FrameException
                    got = ex
                End Try
                Expect(got IsNot Nothing, $"{fn}: no exception, expected {kind}")
                Expect(got.Kind.ToString() = kind, $"{fn}: expected {kind}, got {got.Kind}")
                Continue For
            End If
            Dim o As Double = Num(c(3))
            Dim scale As Double = Num(c(4))
            Dim k As Double = Num(c(5))
            Dim y As Double = call64(args)(entry)
            Dim bound As Double = k * ((eps * scale) + tiny)
            Expect(Math.Abs(y - o) <= bound, $"{fn} entry {entry}: {y} differs from {o} by more than {bound}")
        Next
        Expect(rows > 0, $"no row of {fn} in {fileName}")
        Return rows
    End Function

    Private Sub ReplayNumbers()
        Replay("values.tsv", "fef_uniform", 52, 2.2250738585072014E-308,
               Function(a) FrameApi.FefUniform(a(0), a(1)))
    End Sub

    Private Sub ReplaySingle()
        Replay("values_f32.tsv", "frame_local_stiffness", 23, 1.17549435E-38,
               Function(a)
                   Dim r As Single() = FrameApi.FrameLocalStiffness(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)))
                   Return r.Select(Function(x) CDbl(x)).ToArray()
               End Function)
    End Sub

    Private Sub ReplayArray()
        Replay("values.tsv", "frame_global_stiffness", 52, 2.2250738585072014E-308,
               Function(a) FrameApi.FrameGlobalStiffness(a(0), a(1), a(2),
                                                         New Double() {a(3), a(4)}, New Double() {a(5), a(6)}))
    End Sub

    Private Sub SolveRecord()
        Dim e As Double = 200000000.0, a As Double = 0.01, i As Double = 0.00008, l As Double = 4.0, p As Double = 5.0
        Dim nodes As Double(,) = New Double(,) {{0, 0}, {l, 0}}
        Dim members As Member() = {New Member(0, 1, e, a, i, Release.Neither)}
        Dim supports As Support() = {New Support(0, True, True, True, 0, 0, 0)}
        Dim loads As NodalLoad() = {New NodalLoad(1, 0, -p, 0)}
        Dim model As New FrameModel(nodes, members, supports, loads, New MemberLoad() {})
        FrameApi.FrameCheck(model)
        Dim work(FrameApi.WorkLen(6) - 1) As Double
        Dim disp(5) As Double
        Dim react(5) As Double
        FrameApi.FrameSolve(model, work, disp, react)
        Dim expected As Double = -p * l * l * l / (3 * e * i)
        Expect(Math.Abs(disp(4) - expected) <= 1.0E-9 * Math.Abs(expected), $"tip deflection {disp(4)} is not {expected}")
    End Sub

    Private Sub ReplayMeasured()
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(0) <> "fef_uniform" Then Continue For
            Dim x As Double() = c(1).Split(","c).Select(Function(s) Num(s)).ToArray()
            Dim o As Integer = Integer.Parse(c(2), CultureInfo.InvariantCulture)
            Dim idx As Integer = Integer.Parse(c(3), CultureInfo.InvariantCulture)
            Dim want As Double = Num(c(4))
            Dim result As Uncertain() = FrameApi.FefUniform(Measured.Exact(x(0)), Measured.Exact(x(1)))
            Dim plain As Double() = FrameApi.FefUniform(x(0), x(1))
            Expect(BitConverter.DoubleToInt64Bits(result(o).Value) = BitConverter.DoubleToInt64Bits(plain(o)), "value bits differ from the plain call")
            Expect(result(o).StdDev = 0.0, "std_dev of exact inputs is not 0")
            Dim got As Double = result(o).Gradient(idx)
            Dim ok As Boolean = If(want = 0.0, Math.Abs(got) <= 1.0E-12, Math.Abs((got - want) / want) <= 1.0E-9)
            Expect(ok, $"output {o} input {idx}: {got} vs {want}")
            rows += 1
        Next
        Expect(rows > 0, "no uncertain row of fef_uniform")
        ' A standard deviation and a note, as on the page.
        Dim w As Uncertain() = FrameApi.FefUniform(Measured.Exact(3.0), New Measured(4.0, 2.5))
        Expect(w(2).Warnings.Count = 1 AndAlso w(2).Warnings(0) = "near_limit: l", "near_limit note")
        Expect(w(2).ToString() = "-4 +/- 5 (warning: near_limit: l)", $"text {w(2)}")
    End Sub

    Private Sub Rejected()
        Dim got As FrameException = Nothing
        Try
            FrameApi.FefUniform(1.0, -1.0)
        Catch ex As FrameException
            got = ex
        End Try
        Expect(got IsNot Nothing, "no exception")
        Expect(got.Kind = ErrorKind.InvalidInput, $"kind {got.Kind}")
        Expect(got.Field = "l", $"field '{got.Field}'")
    End Sub

    ' Each function name under a ### header of the page is a public method of the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New HashSet(Of String)(GetType(FrameApi).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^### (\w+)", RegexOptions.Multiline)
            count += 1
            Expect(names.Contains(m.Groups(1).Value), $"{m.Groups(1).Value} is not in the assembly")
        Next
        Expect(count > 50, $"only {count} functions on the page")
    End Sub
End Module

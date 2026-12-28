Imports RiceMath.Frame

Module Program
    Sub Main()
        Console.WriteLine(String.Join(", ", FrameApi.FefUniform(-2.0, 3.0)))
        Try
            FrameApi.FefUniform(1.0, -1.0)
        Catch ex As FrameException
            Console.WriteLine($"{ex.Kind}: {ex.Field}")
        End Try
    End Sub
End Module

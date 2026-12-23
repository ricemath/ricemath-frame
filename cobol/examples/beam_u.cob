*> The beam of beam.cob with measured inputs: load 5 kN/m +/- 0.25, length 4 m +/- 0.1.
*> Units: kN and m. The plain call comes first; then the same call with std_dev.
IDENTIFICATION DIVISION.
PROGRAM-ID. beam-u.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMUNCERT REPLACING ==:P:== BY ==FEF== ==:N:== BY ==2== ==:M:== BY ==6==
    ==:G:== BY ==12==.
01 LOAD-W     COMP-2 VALUE -5.
01 SPAN-L     COMP-2 VALUE 4.
01 END-FORCES.
   05 END-FORCE COMP-2 OCCURS 6.
01 DETAIL-AREA.
   COPY RMDETAIL REPLACING ==:P:== BY ==D==.
01 RC         BINARY-LONG SIGNED.
01 NOTE-PTR   USAGE POINTER.
01 SHOWN      PIC -(6)9.999.
01 TEXT-LINE  PIC X(200).
LINKAGE SECTION.
01 NOTE-TEXT-U PIC X(200) BASED.

PROCEDURE DIVISION.
MAIN.
    *> The plain call.
    CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L
        BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC
    IF RC NOT = RM-FRAME-OK
        STOP RUN RETURNING 1
    END-IF
    *> The uncertain call: one (value, std_dev) pair for each input.
    MOVE LOAD-W TO FEF-VALUE-U(1)
    MOVE 0.25 TO FEF-STD-DEV-U(1)
    MOVE SPAN-L TO FEF-VALUE-U(2)
    MOVE 0.1 TO FEF-STD-DEV-U(2)
    PERFORM CALL-UNCERTAIN
    IF RC NOT = RM-FRAME-OK
        STOP RUN RETURNING 1
    END-IF
    *> The value has the bits of the plain result.
    IF FEF-OUT-VALUE-U(2) NOT = END-FORCE(2)
        DISPLAY "value differs from the plain result"
        STOP RUN RETURNING 1
    END-IF
    COMPUTE SHOWN ROUNDED = FEF-OUT-STD-DEV-U(2)
    DISPLAY "std_dev of V1: " FUNCTION TRIM(SHOWN)
    IF FEF-NOTE-U(2) NOT = RM-FRAME-NOTE-NONE-U
        DISPLAY "unexpected note"
        STOP RUN RETURNING 1
    END-IF
    *> A std_dev of 3 m on the length: l - 2 std_dev is below 0. The call gives status 0 and
    *> a near_limit note; read the note.
    MOVE 3 TO FEF-STD-DEV-U(2)
    PERFORM CALL-UNCERTAIN
    IF RC NOT = RM-FRAME-OK
        STOP RUN RETURNING 1
    END-IF
    IF FUNCTION MOD(FEF-NOTE-U(2), 256) NOT = RM-FRAME-NOTE-NEAR-LIMIT-U
        DISPLAY "expected a near_limit note"
        STOP RUN RETURNING 1
    END-IF
    CALL "rm_frame_note_text" USING BY VALUE FEF-NOTE-U(2) RETURNING NOTE-PTR
    SET ADDRESS OF NOTE-TEXT-U TO NOTE-PTR
    UNSTRING NOTE-TEXT-U DELIMITED BY X"00" INTO TEXT-LINE
    DISPLAY "note: " FUNCTION TRIM(TEXT-LINE)
    *> A negative std_dev is an error.
    MOVE -1 TO FEF-STD-DEV-U(2)
    PERFORM CALL-UNCERTAIN
    IF FUNCTION MOD(RC, 256) NOT = RM-FRAME-BAD-STD-DEV-U
        DISPLAY "expected bad_std_dev"
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "bad std_dev rejected"
    STOP RUN RETURNING 0.

CALL-UNCERTAIN.
    CALL "rm_frame_fef_uniform_propagate" USING BY REFERENCE FEF-VALUE-U(1)
        FEF-STD-DEV-U(1) BY VALUE NULL BY REFERENCE FEF-OUT-VALUE-U(1)
        FEF-OUT-STD-DEV-U(1) FEF-NOTE-U(1) FEF-GRADIENT-U(1) DETAIL-AREA
        RETURNING RC.

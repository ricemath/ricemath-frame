*> A cantilever: length 4 m, point load 10 kN downward at the free end.
*> Units: kN and m.
IDENTIFICATION DIVISION.
PROGRAM-ID. beam.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
*> Uniform load 5 kN/m downward on a 4 m member.
01 LOAD-W     COMP-2 VALUE -5.
01 SPAN-L     COMP-2 VALUE 4.
01 END-FORCES.
   05 END-FORCE COMP-2 OCCURS 6.
01 DETAIL-AREA.
   COPY RMDETAIL REPLACING ==:P:== BY ==D==.
01 RC         BINARY-LONG SIGNED.
01 K          BINARY-LONG SIGNED.
01 SHOWN      PIC -(6)9.999.

PROCEDURE DIVISION.
MAIN.
    CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L
        BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC
    IF RC NOT = RM-FRAME-OK
        DISPLAY "error " RC ": " D-REASON
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "fixed end forces N1 V1 M1 N2 V2 M2:"
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 6
        COMPUTE SHOWN ROUNDED = END-FORCE(K)
        DISPLAY FUNCTION TRIM(SHOWN)
    END-PERFORM
    *> A length of zero is rejected: the program gets a status and goes on.
    MOVE 0 TO SPAN-L
    CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L
        BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC
    MOVE RC TO SHOWN
    DISPLAY "status for length 0: " FUNCTION TRIM(SHOWN)
    STOP RUN RETURNING 0.

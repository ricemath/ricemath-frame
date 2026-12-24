*> Numbers with an uncertainty (WORKING-STORAGE). Optional: a program that does not COPY this
*> file sees no change. Use it with the C functions that end in _propagate, because COBOL
*> passes arrays by reference:
*>   COPY RMUNCERT REPLACING ==:P:== BY ==FEF==  ==:N:== BY ==2==  ==:M:== BY ==6==  ==:G:== BY ==12==.
*> :N: is the number of inputs, :M: the number of outputs, :G: is :M: times :N:.
*> One measured number for each input, in the order of the plain function: the value in
*> :P:-VALUE-U and the standard deviation in :P:-STD-DEV-U. A std_dev of 0 is an exact input.
*> CORR-U is the correlation matrix; call with BY VALUE NULL for independent inputs.
*> After the call read :P:-NOTE-U (0, or kind + 256 * (input position + 1)) for each output:
*> kind 1 is near_limit (the result is valid), kind 2 is unavailable (value and std_dev are NaN).
*> A near_limit call gives status 0. Get the text with CALL "rm_frame_note_text" (see
*> examples/beam_u.cob).
78 RM-FRAME-BAD-STD-DEV-U VALUE 7.
78 RM-FRAME-BAD-CORRELATION-U VALUE 8.
78 RM-FRAME-UNAVAILABLE-U VALUE 9.
78 RM-FRAME-NOTE-NONE-U VALUE 0.
78 RM-FRAME-NOTE-NEAR-LIMIT-U VALUE 1.
78 RM-FRAME-NOTE-UNAVAILABLE-U VALUE 2.
01 :P:-U.
   05 :P:-VALUE-U COMP-2 OCCURS :N:.
   05 :P:-STD-DEV-U COMP-2 OCCURS :N:.
   05 :P:-OUT-VALUE-U COMP-2 OCCURS :M:.
   05 :P:-OUT-STD-DEV-U COMP-2 OCCURS :M:.
   05 :P:-NOTE-U BINARY-LONG SIGNED OCCURS :M:.
   05 :P:-GRADIENT-U COMP-2 OCCURS :G:.

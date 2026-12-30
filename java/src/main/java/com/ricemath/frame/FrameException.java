package com.ricemath.frame;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A C library failure with all caller-owned error details copied to Java. */
public final class FrameException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Error categories in the C header. */
    public enum Kind {
        /** Successful operation. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** Unstable model. */ UNSTABLE,
        /** No finite value. */ NO_VALUE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown category. */ UNKNOWN_ERROR,
        /** A std_dev is negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix is not valid. */ BAD_CORRELATION,
        /** The output has no correct std_dev. */ UNAVAILABLE;
        static Kind from(int kind) {
            return kind >= 0 && kind <= 9 ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** Error category. */ public final Kind kind;
    /** Encoded C error. */ public final int code;
    /** Bit flags identifying valid detail fields. */ public final int set;
    /** Expected integer (unsigned C bits). */ public final long expected;
    /** Found integer (unsigned C bits). */ public final long found;
    /** Index (unsigned C bits). */ public final long index;
    /** Expected floating value. */ public final double expectedValue;
    /** Found floating value. */ public final double foundValue;
    /** Core argument field. */ public final String field;
    /** Reason text. */ public final String reason;
    /** An error that Java finds before the C call (the same kinds as the C library). */
    FrameException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        code = kind.ordinal();
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }
    FrameException(int status, MemorySegment detail) {
        super(Kind.from(status & 255) + ": " + detail.asSlice(48, 32).getString(0)
              + ": " + detail.asSlice(80, 128).getString(0));
        kind = Kind.from(status & 255);
        code = detail.get(JAVA_INT, 0);
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.asSlice(48, 32).getString(0);
        reason = detail.asSlice(80, 128).getString(0);
    }
}

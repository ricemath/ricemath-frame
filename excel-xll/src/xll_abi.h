#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interoperability declarations for 64-bit Windows only; no SDK headers.
 * Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04). */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The reference-bearing union occupies 24 bytes on Win64. The 4-byte tag
 * follows at 24; 8-byte union alignment rounds the complete object to 32. */
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 tag");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback12)(int, int, XLOPER12 **, XLOPER12 *);
#endif

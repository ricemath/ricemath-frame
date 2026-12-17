/* Given the loaded XLL, keep the 3-D functions bit-equal to the C library. */
static void frame3d_range(XLOPER12 *range_out, XLOPER12 *cells, const double *values, int size) {
    for (int i = 0; i < size; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    *range_out = (XLOPER12){.val.array = {cells, 1, size}, .xltype = xltypeMulti};
}
static int frame3d_check(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *Rotation)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Local3)(double, double, double, double, double, double, double);
    typedef XLOPER12 *(WINAPI *Global3)(double, double, double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Amplify)(double, double, double);
    typedef XLOPER12 *(WINAPI *Combine)(XLOPER12 *, XLOPER12 *);
    Rotation rotation = NULL; Local3 local = NULL; Global3 global = NULL; Amplify amplify = NULL; Combine combine = NULL;
#define LOAD(variable, symbol) if (!load_symbol(dll, symbol, (void *)&(variable), sizeof(variable))) { return 0; }
    LOAD(rotation, "xll_frame3d_rotation"); LOAD(local, "xll_frame3d_local_stiffness");
    LOAD(global, "xll_frame3d_global_stiffness"); LOAD(amplify, "xll_frame3d_amplify_p_delta_af");
    LOAD(combine, "xll_frame3d_combine");
#undef LOAD
    const double start[3] = {1, 2, 3}; const double end[3] = {3, 5, 9}; const double up[3] = {0, 0, 1};
    const double factors[2] = {2, -1}; const double cases[4] = {1, 2, 3, 5};
    XLOPER12 cells[5][4]; XLOPER12 a; XLOPER12 b; XLOPER12 c; XLOPER12 f; XLOPER12 v;
    frame3d_range(&a, cells[0], start, 3); frame3d_range(&b, cells[1], end, 3); frame3d_range(&c, cells[2], up, 3);
    frame3d_range(&f, cells[3], factors, 2); frame3d_range(&v, cells[4], cases, 4);
    double want[144];
    check(rm_frame_frame3d_rotation(start, end, up, want, NULL) == 0); compare(rotation(&a, &b, &c), want, 9);
    numeric_error(rotation(&a, &a, &c));
    check(rm_frame_frame3d_local_stiffness(200, 80, 10, 3, 4, 2, 7, want, NULL) == 0); compare(local(200, 80, 10, 3, 4, 2, 7), want, 144);
    numeric_error(local(200, 80, 10, 3, 4, 2, 0));
    check(rm_frame_frame3d_global_stiffness(200, 80, 10, 3, 4, 2, start, end, up, want, NULL) == 0);
    compare(global(200, 80, 10, 3, 4, 2, &a, &b, &c), want, 144);
    numeric_error(global(-200, 80, 10, 3, 4, 2, &a, &b, &c));
    check(rm_frame_frame3d_amplify_p_delta_af(2, 100, 300, want, NULL) == 0);
    const XLOPER12 *scalar = amplify(2, 100, 300);
    check(scalar != NULL && scalar->xltype == xltypeNum && same_bits(scalar->val.num, want[0]));
    numeric_error(amplify(2, 300, 300));
    check(rm_frame_frame3d_combine(cases, factors, 2, 2, want, NULL) == 0); compare(combine(&f, &v), want, 2);
    v.val.array.columns = 3; numeric_error(combine(&f, &v));
    return 1;
}

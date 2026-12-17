/* Given the inclined and band UDFs, when they run, then their bits equal the C library's. */
static int inclined_band(HMODULE dll) {
    unsigned before = failures;
    double k[9] = {4, 1, 0, 1, 5, 2, 0, 2, 6};
    double f[3] = {1, 2, 3};
    double dense[9] = {2, -1, 0, -1, 2, -1, 0, -1, 2};
    double rhs[3] = {1, 1, 1};
    double want[12];
    double band[6];
    size_t width = 0;
    XLOPER12 *ranges[3] = {&replay_ranges[0], &replay_ranges[1], &replay_ranges[2]};

    double angle[2] = {0.6, 0.8};
    check(rm_frame_inclined_rotation(0.6, 0.8, want, NULL) == 0);
    compare(invoke_udf(dll, "inclined_rotation", angle, ranges), want, 9);

    double support[3] = {0, 0.6, 0.8};
    check(set_range(0, k, 9) && set_range(1, f, 3));
    memcpy(want, k, sizeof(k));
    memcpy(want + 9, f, sizeof(f));
    check(rm_frame_inclined_restrain(want, 9, want + 9, 3, 0, 0.6, 0.8, NULL) == 0);
    compare(invoke_udf(dll, "inclined_restrain", support, ranges), want, 12);

    check(set_range(0, f, 3));
    memcpy(want, f, sizeof(f));
    check(rm_frame_inclined_restore(want, 3, 0, 0.6, 0.8, NULL) == 0);
    compare(invoke_udf(dll, "inclined_restore", support, ranges), want, 3);

    double order[2] = {3, 1};
    check(set_range(0, dense, 9));
    check(rm_frame_half_bandwidth(dense, 9, 3, &width, NULL) == 0 && width == 1);
    const XLOPER12 *half = invoke_udf(dll, "half_bandwidth", order, ranges);
    check(half != NULL && half->xltype == xltypeNum && same_bits(half->val.num, 1));
    check(rm_frame_band_from_dense(dense, 9, 3, 1, band, 6, NULL) == 0);
    compare(invoke_udf(dll, "band_from_dense", order, ranges), band, 6);

    double bandwidth[1] = {1};
    check(set_range(0, band, 6) && set_range(1, rhs, 3));
    memcpy(want, rhs, sizeof(rhs));
    check(rm_frame_band_ldlt_solve(band, 6, 1, want, 3, NULL) == 0);
    compare(invoke_udf(dll, "band_ldlt_solve", bandwidth, ranges), want, 3);

    double outside[3] = {5, 1, 0};
    check(set_range(0, f, 3));
    numeric_error(invoke_udf(dll, "inclined_restore", outside, ranges));
    return failures == before;
}

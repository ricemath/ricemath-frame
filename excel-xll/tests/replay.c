/* Replay is included by harness.c so the existing gate links every check. */
static unsigned replay(HMODULE dll, const char *path) {
    (void)dll; (void)path;
    (void)fprintf(stderr, "XLL replay and complete export coverage are not implemented\n");
    return 1;
}

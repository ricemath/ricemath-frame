/* Given the loaded XLL, keep its user guide and example equal to its exports. */
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t size = strlen(line);
    if (size != 0 && line[size - 1] == '\n') { line[--size] = '\0'; }
    if (size != 0 && line[size - 1] == '\r') { line[size - 1] = '\0'; }
    return 1;
}
static int docs_example(HMODULE dll, char lines[4][256]) {
    static const struct {
        const char *function;
        const char *label;
        double args[4];
        size_t entry;
    } examples[] = {
        {"frame_local_stiffness", "FRAME.FRAME_LOCAL_STIFFNESS(20,2,3,5)[1]", {20,2,3,5}, 0},
        {"fef_uniform", "FRAME.FEF_UNIFORM(2,5)[2]", {2,5,0,0}, 1},
        {"work_len", "FRAME.WORK_LEN(6)", {6,0,0,0}, 0},
        {"fef_uniform", "FRAME.FEF_UNIFORM(2,0)", {2,0,0,0}, 0}
    };
    for (size_t j = 0; j < sizeof(examples) / sizeof(examples[0]); ++j) {
        XLOPER12 *result = invoke_udf(dll, examples[j].function, examples[j].args, NULL);
        if (result == NULL) { return 0; }
        int written = 0;
        if (j == 3) {
            if (result->xltype != xltypeErr || result->val.err != xlerrNum) { return 0; }
            written = snprintf(lines[j], 256, "%s = #NUM!", examples[j].label);
        } else {
            double value = 0;
            if (result->xltype == xltypeNum) { value = result->val.num; }
            else if (result->xltype == xltypeMulti && result->val.array.rows == 1 &&
                     result->val.array.columns > (int)examples[j].entry &&
                     result->val.array.lparray != NULL &&
                     result->val.array.lparray[examples[j].entry].xltype == xltypeNum) {
                value = result->val.array.lparray[examples[j].entry].val.num;
            } else { return 0; }
            written = snprintf(lines[j], 256, "%s = %.12g", examples[j].label, value);
        }
        if (written < 0 || written >= 256) { return 0; }
        (void)puts(lines[j]);
    }
    return 1;
}
static int docs_check(HMODULE dll) {
    char expected[4][256];
    if (!docs_example(dll, expected)) {
        (void)fprintf(stderr, "XLL docs: example UDF failed\n"); return 0;
    }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL docs: cannot open docs/excel-xll.md\n"); return 0; }
    unsigned found[sizeof(names) / sizeof(names[0])] = {0};
    char line[8192];
    size_t line_number = 0; size_t example_line = 0;
    int marker = 0; int block = 0; int closed = 0; int valid = 1;
    while (docs_line(file, line, sizeof(line))) {
        ++line_number;
        for (size_t j = 0; j < sizeof(names) / sizeof(names[0]); ++j) {
            char prefix[128];
            (void)snprintf(prefix, sizeof(prefix), "| `%s` |", names[j]);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++found[j]; }
        }
        if (block != 0) {
            if (strcmp(line, "```") == 0) { closed = 1; block = 0; continue; }
            if (example_line >= 4 || strcmp(line, expected[example_line]) != 0) {
                (void)fprintf(stderr, "XLL docs: first differing line %zu: %s\nexpected: %s\n",
                              line_number, line, example_line < 4 ? expected[example_line] : "```");
                valid = 0; break;
            }
            ++example_line;
        } else if (marker != 0) {
            if (strcmp(line, "```text") != 0) {
                (void)fprintf(stderr, "XLL docs: expected text fence at line %zu: %s\n", line_number, line);
                valid = 0; break;
            }
            marker = 0; block = 1;
        } else if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            if (closed != 0) { valid = 0; break; }
            marker = 1;
        }
    }
    if (ferror(file) != 0) { valid = 0; }
    if (fclose(file) != 0) { valid = 0; }
    if (closed == 0 || example_line != 4) {
        (void)fprintf(stderr, "XLL docs: missing or incomplete example block (%zu lines)\n", example_line); valid = 0;
    }
    for (size_t j = 0; j < sizeof(names) / sizeof(names[0]); ++j) {
        if (registered[j] != 1 || found[j] != 1) {
            (void)fprintf(stderr, "XLL docs: %s needs exactly one function table row\n", names[j]); valid = 0;
        }
    }
    return valid;
}

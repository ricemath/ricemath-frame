/* Helpers of the COBOL tests: fixture rows, the pass rule and a hex dump of results. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LINE 65536
#define MAXARG 512

/* Prototypes of the entry points that the COBOL programs call. */
int rm_open(void *path);
int rm_next(void *name, void *a, void *f);
int rm_judge(int rc, void *out, int count, int index, int single, void *names);
int rm_num(void *text, void *out);
int rm_numf(void *text, void *out);
int rm_summary(void);
int rm_dump(void *label, int rc, void *data, size_t n);
int rm_judge_list(int rc, void *out, int count, int single, void *names);
int rm_arg_count(void);
int rm_case(void);
int rm_dump_text(void *label, void *text);

static FILE *rows_file;
static char line[LINE];
static char want[64];
static double expect_o, expect_scale, expect_k;
/* The lists of the o and scale columns, for rows that check many values. */
static double list_o[MAXARG], list_scale[MAXARG];
static int list_count, arg_count;
static int total, failures;
/* The arguments of the first row: the error rows of the imposed truss files write a dash. */
static char first_args[LINE];

/* A COBOL table of 32 bytes: the text, then spaces. */
static void pad(char out[32], const char *text) {
    size_t n = strlen(text);
    memset(out, ' ', 32);
    memcpy(out, text, n < 32 ? n : 32);
}

int rm_open(void *path) {
    rows_file = fopen((const char *)path, "r");
    if (!rows_file) return 1;
    /* Skip the comment lines and an optional header; the first row stays unread. */
    long start = ftell(rows_file);
    while (fgets(line, LINE, rows_file)) {
        if (line[0] != '#') {
            if (strncmp(line, "function\t", 9) != 0) fseek(rows_file, start, SEEK_SET);
            return 0;
        }
        start = ftell(rows_file);
    }
    return 1;
}

/* Read a comma-separated list of numbers. Returns how many. */
static int read_list(char *text, double *out) {
    int n = 0;
    for (char *v = text; *v && n < MAXARG; n++) {
        char *end;
        out[n] = strtod(v, &end);
        v = *end == ',' ? end + 1 : end;
    }
    return n;
}

/* Read one row. Returns 1 for a row and 0 at the end of the file. */
int rm_next(void *name, void *a, void *f) {
    char *name_bytes = name;
    double *values = a;
    float *narrow = f;
    char *part[9];
    char *at = line;
    int count = 0;
    do {
        if (!fgets(line, LINE, rows_file)) return 0;
    } while (line[0] == '#' || line[0] == '\n');
    for (int i = 0; i < 9; i++) {
        part[i] = at;
        at += strcspn(at, "\t\n");
        if (*at) *at++ = 0;
    }
    /* A row with a case column (tests/data/truss_imposed.tsv) has 8 columns: drop the case. */
    if (*part[7] && !*part[8] && strstr(part[0], "_imposed")) {
        for (int i = 1; i < 8; i++) part[i] = part[i + 1];
        if (strcmp(part[1], "-") == 0) part[1] = first_args;
        else if (!first_args[0]) snprintf(first_args, sizeof first_args, "%s", part[1]);
    }
    pad(name_bytes, part[0]);
    snprintf(want, sizeof want, "%s", part[2]);
    expect_o = strtod(part[3], NULL);
    expect_scale = strtod(part[4], NULL);
    expect_k = strtod(part[5], NULL);
    /* The groups of a row (model; extra values) are one list for the COBOL program. */
    for (char *c = part[1]; *c; c++)
        if (*c == ';') *c = ',';
    list_count = read_list(part[3], list_o);
    read_list(part[4], list_scale);
    for (char *v = part[1]; *v && count < MAXARG; count++) {
        char *end;
        values[count] = strtod(v, &end);
        narrow[count] = (float)values[count];
        v = *end == ',' ? end + 1 : end;
    }
    arg_count = count;
    return 1;
}

/* The kind of error row of the imposed truss files: 0 none, 1 strain, 2 prescribed, 3 nonfixed, 4 Unstable. */
int rm_case(void) {
    static const char *names[] = {"-", "strain", "prescribed", "nonfixed", "Unstable"};
    for (int i = 1; i < 5; i++)
        if (strcmp(want, names[i]) == 0) return i;
    return 0;
}

/* How many numbers the last row has in its argument column. */
int rm_arg_count(void) {
    return arg_count;
}

/* The status that the row asks for. names: the C arguments, comma-separated. */
static int wanted_code(const char *names) {
    static const char *model[] = {"nodes", "bars", "members", "supports", "loads", "member_loads"};
    const char *bad;
    int position = 1;
    if (strcmp(want, "-") == 0) return 0;
    if (strcmp(want, "Unstable") == 0) return 2;
    if (strcmp(want, "NoValue") == 0) return 3;
    /* An error is "InvalidInput:name" or only the name of the argument. */
    bad = strchr(want, ':');
    bad = bad ? bad + 1 : want;
    if (strcmp(bad, "nonfixed") == 0) bad = "prescribed"; /* a prescribed value on a free dof */
    for (int i = 0; i < 6; i++)
        if (strcmp(bad, model[i]) == 0) bad = "model";
    for (const char *p = names; *p; position++) {
        size_t n = strcspn(p, ",");
        if (n == strlen(bad) && strncmp(p, bad, n) == 0) return 1 + 256 * position;
        p += p[n] ? n + 1 : n;
    }
    /* The members of a linear load are named w1, w2, a and b; C names no argument for them. */
    if (strcmp(bad, "w1") == 0 || strcmp(bad, "w2") == 0 || strcmp(bad, "a") == 0 ||
        strcmp(bad, "b") == 0)
        return 1;
    return -1;
}

/* out holds count values, all 91 before the call. A rejected call must not change them. */
int rm_judge(int rc, void *out, int count, int index, int single, void *names) {
    const double *d = out;
    const float *s = out;
    int ok = rc == wanted_code((const char *)names);
    total++;
    if (ok && rc == 0) {
        double eps = ldexp(1.0, single ? -23 : -52);
        double tiny = ldexp(1.0, single ? -126 : -1022);
        double y = single ? (double)s[index] : d[index];
        ok = fabs(y - expect_o) <= expect_k * (eps * expect_scale + tiny);
    } else if (ok) {
        for (int i = 0; i < count; i++) ok &= (single ? (double)s[i] : d[i]) == 91.0;
    }
    if (!ok && ++failures <= 20) printf("FAIL row %d: status %d, want %s\n", total, rc, want);
    return 0;
}

/* Like rm_judge, but every value of out must agree with the lists o and scale of the row. */
int rm_judge_list(int rc, void *out, int count, int single, void *names) {
    const double *d = out;
    const float *s = out;
    int ok = rc == wanted_code((const char *)names);
    total++;
    if (ok && rc == 0) {
        double eps = ldexp(1.0, single ? -23 : -52);
        double tiny = ldexp(1.0, single ? -126 : -1022);
        ok = count == list_count;
        for (int i = 0; ok && i < count; i++) {
            double y = single ? (double)s[i] : d[i];
            ok = fabs(y - list_o[i]) <= expect_k * (eps * list_scale[i] + tiny);
        }
    } else if (ok && rc != 2) { /* an unstable solve may leave partial results */
        for (int i = 0; i < count; i++) ok &= (single ? (double)s[i] : d[i]) == 91.0;
    }
    if (!ok && ++failures <= 20) printf("FAIL row %d: status %d, want %s\n", total, rc, want);
    return 0;
}

/* Decimal text to the exact C number. */
int rm_num(void *text, void *out) {
    *(double *)out = strtod((const char *)text, NULL);
    return 0;
}

int rm_numf(void *text, void *out) {
    *(float *)out = strtof((const char *)text, NULL);
    return 0;
}

int rm_summary(void) {
    printf("%d rows replayed, %d failures\n", total, failures);
    return failures != 0 || total == 0;
}

int rm_dump(void *label, int rc, void *data, size_t n) {
    const unsigned char *p = data;
    printf("%s %d ", (const char *)label, rc);
    for (size_t i = 0; i < n; i++) printf("%02x", p[i]);
    printf("\n");
    return 0;
}

int rm_dump_text(void *label, void *text) {
    printf("%s %s\n", (const char *)label, (const char *)text);
    return 0;
}

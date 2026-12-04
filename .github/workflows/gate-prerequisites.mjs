import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdtempSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = [
  "c++",
  "cargo",
  "cc",
  "clang-tidy",
  "cppcheck",
  "g++",
  "gcc",
  "go",
  "gofumpt",
  "goimports",
  "golangci-lint",
  "mh_lint",
  "mh_metric",
  "mh_style",
  "mkoctfile",
  "node",
  "octave",
  "perl",
  "perlcritic",
  "perltidy",
  "prove",
  "python3",
  "ruff",
  "rustup",
  "staticcheck",
  "tsc",
  "wine",
  "x86_64-w64-mingw32-gcc",
  "eslint",
  "prettier",
];
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

function sandbox(run) {
  const directory = mkdtempSync(join(tmpdir(), "frame-gate-"));
  try {
    return run(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

function probe({
  missingTool,
  missingTarget,
  rustupFails,
  module,
  component,
  packageName,
  versionsAvailable,
} = {}) {
  return sandbox((directory) => {
    const bin = join(directory, "bin");
    const prefix = join(directory, "js-tools");
    mkdirSync(bin);
    mkdirSync(join(directory, "tools"));
    writeFileSync(join(directory, "tools/gate.sh"), gate);
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== packageName)
        mkdirSync(join(prefix, "node_modules", name), { recursive: true });
    }
    const scripts = {
      dirname: 'printf "%s\\n" "${1%/*}"',
      rustup: rustupFails
        ? "exit 9"
        : `printf '%s\\n' ${targets.filter((t) => t !== missingTarget).join(" ")}`,
      cargo: 'echo "unexpected cargo invocation" >&2; exit 73',
      perl: module?.startsWith("Perl")
        ? `[[ "$1" != "-M${module.slice(5)}" ]]`
        : "exit 0",
      python3: module === "Python pytest" ? "exit 1" : "exit 0",
    };
    if (component || versionsAvailable) {
      scripts.cargo = `if [[ "$*" == "${component} --version" ]]; then exit 1; fi\nif [[ "$*" == *"--version" ]]; then exit 0; fi\necho "unexpected cargo invocation" >&2; exit 73`;
    }
    for (const name of [...tools, "dirname"]) {
      if (name !== missingTool) {
        writeFileSync(
          join(bin, name),
          `#!/bin/bash\n${scripts[name] ?? "exit 0"}\n`,
          {
            mode: 0o755,
          },
        );
      }
    }
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: directory,
      env: { HOME: directory, PATH: bin, RICEMATH_JS_TOOLS: prefix },
      encoding: "utf8",
      timeout: 30000,
    });
  });
}

function rejected(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

// Given one missing tool, when the gate starts, then it fails before cargo.
for (const missingTool of tools) {
  test(`requires tool ${missingTool}`, () => {
    rejected(
      probe({ missingTool }),
      `required tool ${missingTool} is not installed`,
    );
  });
}

// Given one missing target or a failing rustup, when checked, then it fails explicitly.
for (const missingTarget of targets) {
  test(`requires target ${missingTarget}`, () => {
    rejected(
      probe({ missingTarget }),
      `required Rust target ${missingTarget} is not installed (rustup target add ${missingTarget})`,
    );
  });
}
test("reports rustup failure", () => {
  rejected(probe({ rustupFails: true }), "cannot list installed Rust targets");
});

for (const module of [
  "Perl FFI::Platypus",
  "Perl Test2::V0",
  "Python pytest",
]) {
  test(`requires ${module}`, () => {
    rejected(
      probe({ module }),
      `required ${module.split(" ")[0]} module ${module.split(" ")[1]} is missing`,
    );
  });
}
for (const [component, name] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
]) {
  test(`requires ${name} component`, () => {
    rejected(
      probe({ component }),
      `required Rust component ${name} is missing`,
    );
  });
}
for (const packageName of ["@types/node", "typescript-eslint"]) {
  test(`requires JavaScript package ${packageName}`, () => {
    rejected(
      probe({ packageName }),
      `required JavaScript package ${packageName} is missing`,
    );
  });
}

test("all prerequisites allow the gate to reach cargo checks", () => {
  const result = probe({ versionsAvailable: true });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|gate: ERROR:/,
  );
});

const workflowStep = 'step "workflow actions are pinned by full commit hash"';
function checkWorkflow(contents, emptyFolder = false) {
  const start = gate.indexOf(workflowStep);
  assert.notEqual(start, -1, "gate must check workflow action pins");
  const end = gate.indexOf('\nstep "', start + workflowStep.length);
  const script = gate.slice(start, end < 0 ? undefined : end);
  return sandbox((directory) => {
    if (contents !== undefined || emptyFolder) {
      mkdirSync(join(directory, ".github/workflows"), { recursive: true });
      if (contents !== undefined)
        writeFileSync(join(directory, ".github/workflows/test.yml"), contents);
    }
    return spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -euo pipefail\nstep() { :; }\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${script}`,
      ],
      {
        cwd: directory,
        encoding: "utf8",
        timeout: 30000,
      },
    );
  });
}

// Given workflow actions, when checked, then only full hashes with tags pass.
for (const [label, contents, status] of [
  ["no workflow folder", undefined, 0],
  ["empty workflow folder", undefined, 0],
  ["no actions", "name: test\n", 0],
  ["unpinned action", "    - uses: actions/checkout@v4\n", 1],
  ["pinned action", `    - uses: actions/checkout@${"a".repeat(40)} # v4\n`, 0],
  ["pinned subpath", `      uses: owner/repo/path@${"B".repeat(40)} # v1\n`, 0],
  ["missing tag", `    - uses: actions/checkout@${"a".repeat(40)}\n`, 1],
  ["invalid hex", `    - uses: actions/checkout@${"g".repeat(40)} # v4\n`, 1],
  ["missing owner", `    - uses: checkout@${"a".repeat(40)} # v4\n`, 1],
  [
    "no final newline",
    `    - uses: actions/checkout@${"a".repeat(40)} # v4`,
    0,
  ],
  [
    "unpinned after pinned",
    `    - uses: actions/checkout@${"a".repeat(40)} # v4\n    - uses: owner/repo@v1\n`,
    1,
  ],
  ["short hash", `    - uses: actions/checkout@${"a".repeat(39)} # v4\n`, 1],
]) {
  test(`workflow pins: ${label}`, () => {
    const result = checkWorkflow(contents, label === "empty workflow folder");
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

test("only repository-file guards can skip checks", () => {
  for (const line of gate
    .split("\n")
    .filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/,
    );
  }
  assert.doesNotMatch(
    gate,
    /\bhave(?:_go|_xll)?\(\)|if .*command -v|if .*rustup target/,
  );
  assert.match(
    gate,
    /node --test \.github\/workflows\/gate-prerequisites\.mjs/,
  );
});

const releaseMarker = 'step "release files: CITATION.cff and .zenodo.json"';
const zenodoText = `{
  "title": "ricemath-frame",
  "upload_type": "software",
  "creators": [
    {
      "name": "Rice, Kevin J.",
      "orcid": ""
    }
  ],
  "license": "MIT OR Apache-2.0",
  "doi": "",
  "publication_date": ""
}
`;

function runReleaseStep(directory) {
  const start = gate.indexOf(releaseMarker);
  assert.notEqual(start, -1, "gate must check release files");
  const end = gate.indexOf('\nstep "', start + releaseMarker.length);
  assert.notEqual(end, -1, "release-file step must end before the next step");
  const script = gate.slice(start, end);
  return spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -euo pipefail\nstep() { :; }\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${script}`,
    ],
    {
      cwd: directory,
      encoding: "utf8",
      timeout: 30000,
    },
  );
}

function withReleaseCopies(mutate) {
  return sandbox((directory) => {
    writeFileSync(
      join(directory, "CITATION.cff"),
      readFileSync(join(root, "CITATION.cff")),
    );
    writeFileSync(
      join(directory, ".zenodo.json"),
      readFileSync(join(root, ".zenodo.json")),
    );
    mutate(directory);
    return runReleaseStep(directory);
  });
}

function assertRejected(result, pattern) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, pattern);
}

// Given the release files, when the gate step runs, then the real files pass.
test("release files: real CITATION.cff and .zenodo.json pass", () => {
  assert.equal(readFileSync(join(root, ".zenodo.json"), "utf8"), zenodoText);
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  assert.match(citation, /^cff-version: 1\.2\.0$/m);
  assert.match(citation, /^title: "ricemath-frame"$/m);
  assert.match(citation, /^license: "MIT OR Apache-2\.0"$/m);
  for (const key of ["orcid", "doi", "date-released"]) {
    for (const line of citation.split("\n")) {
      const match = line.match(new RegExp(`^\\s*${key}\\s*:\\s*(.*)$`));
      if (match)
        assert.ok(['""', "''", ""].includes(match[1].trim()), line);
    }
  }
  const result = runReleaseStep(root);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given a copy with a filled doi, when the step runs, then that file fails.
test("release files: filled doi in .zenodo.json fails", () => {
  const result = withReleaseCopies((directory) => {
    const zenodo = JSON.parse(
      readFileSync(join(directory, ".zenodo.json"), "utf8"),
    );
    zenodo.doi = "filled";
    writeFileSync(join(directory, ".zenodo.json"), JSON.stringify(zenodo));
  });
  assertRejected(result, /release files: \.zenodo\.json doi must be empty/);
});

test("release files: filled doi in CITATION.cff fails", () => {
  const result = withReleaseCopies((directory) => {
    const text = readFileSync(join(directory, "CITATION.cff"), "utf8");
    writeFileSync(
      join(directory, "CITATION.cff"),
      `${text.replace(/\s*$/, "")}\ndoi: "filled"\n`,
    );
  });
  assertRejected(
    result,
    /release files: CITATION\.cff doi must be absent or empty/,
  );
});

// Given an explicit empty owner field, when the step runs, then it still passes.
test("release files: empty doi in CITATION.cff passes", () => {
  const result = withReleaseCopies((directory) => {
    const text = readFileSync(join(directory, "CITATION.cff"), "utf8");
    writeFileSync(
      join(directory, "CITATION.cff"),
      `${text.replace(/\s*$/, "")}\ndoi: ""\n`,
    );
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("release files: filled publication_date fails", () => {
  const result = withReleaseCopies((directory) => {
    const zenodo = JSON.parse(
      readFileSync(join(directory, ".zenodo.json"), "utf8"),
    );
    zenodo.publication_date = "2026-12-04";
    writeFileSync(join(directory, ".zenodo.json"), JSON.stringify(zenodo));
  });
  assertRejected(
    result,
    /release files: \.zenodo\.json publication_date must be empty/,
  );
});

test("release files: filled creator orcid fails", () => {
  const result = withReleaseCopies((directory) => {
    const zenodo = JSON.parse(
      readFileSync(join(directory, ".zenodo.json"), "utf8"),
    );
    zenodo.creators[0].orcid = "filled";
    writeFileSync(join(directory, ".zenodo.json"), JSON.stringify(zenodo));
  });
  assertRejected(
    result,
    /release files: \.zenodo\.json creators\[0\]\.orcid must be empty/,
  );
});

test("release files: filled date-released fails", () => {
  const result = withReleaseCopies((directory) => {
    const text = readFileSync(join(directory, "CITATION.cff"), "utf8");
    writeFileSync(
      join(directory, "CITATION.cff"),
      `${text.replace(/\s*$/, "")}\ndate-released: "2026-12-04"\n`,
    );
  });
  assertRejected(
    result,
    /release files: CITATION\.cff date-released must be absent or empty/,
  );
});

test("release files: invalid .zenodo.json fails", () => {
  const result = withReleaseCopies((directory) => {
    writeFileSync(join(directory, ".zenodo.json"), "{");
  });
  assertRejected(result, /release files: \.zenodo\.json is not JSON/);
});

test("release files: missing .zenodo.json fails", () => {
  const result = sandbox((directory) => {
    writeFileSync(
      join(directory, "CITATION.cff"),
      readFileSync(join(root, "CITATION.cff")),
    );
    return runReleaseStep(directory);
  });
  assertRejected(result, /release files: \.zenodo\.json is missing/);
});

test("release files: a different title fails", () => {
  const result = withReleaseCopies((directory) => {
    const zenodo = JSON.parse(
      readFileSync(join(directory, ".zenodo.json"), "utf8"),
    );
    zenodo.title = "other";
    writeFileSync(join(directory, ".zenodo.json"), JSON.stringify(zenodo));
  });
  assertRejected(
    result,
    /release files: \.zenodo\.json title must equal the title of CITATION\.cff/,
  );
});

// Given ci.yml, when read, then it runs the setup, the tests and the gate.
test("ci.yml runs the gate and pins every action", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on: \[push, pull_request\]$/m);
  assert.match(ci, /^permissions:\n {2}contents: read$/m);
  assert.match(ci, /^ {2}gate:$/m);
  assert.match(ci, /^ {4}runs-on: ubuntu-24\.04$/m);
  assert.match(
    ci,
    /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/,
  );
  assert.match(ci, /rustup default 1\.100\.1/);
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain/);
  assert.match(ci, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(ci, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(ci, /nice -n 10 tools\/gate\.sh/);
  const jobs = ci.split(/^jobs:\n/m)[1];
  const jobNames = jobs
    .split("\n")
    .filter((line) => /^ {2}[A-Za-z0-9_-]+:$/.test(line));
  assert.deepEqual(jobNames, ["  gate:"]);
  const uses = ci.split("\n").filter((line) => /^\s*(-\s*)?uses:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses) {
    assert.match(
      line,
      /uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}\s+#\s+\S/,
    );
  }
  const result = checkWorkflow(ci);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given gate-setup.sh, when read, then it installs the prerequisite tools.
test("gate-setup.sh names the prerequisite installs", () => {
  const setup = readFileSync(
    join(root, ".github/workflows/gate-setup.sh"),
    "utf8",
  );
  for (const text of [
    "sudo apt-get install -y",
    "build-essential",
    "clang-tidy",
    "cppcheck",
    "gcc-mingw-w64-x86-64",
    "libffi-platypus-perl",
    "liboctave-dev",
    "libperl-critic-perl",
    "libtest2-suite-perl",
    "octave",
    "perltidy",
    "wine",
    "wine64",
    "rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu",
    "sudo npm install --global typescript@5.9.3",
    "ruff==0.17.6",
    "pytest==9.2.0",
    "miss_hit==0.9.44",
    "eslint@9.39.5",
    "prettier@3.10.1",
    "typescript-eslint@8.74.0",
    "@types/node@22.20.7",
    ".local/share/ricemath-js-tools",
    "mvdan.cc/gofumpt@v0.8.0",
    "golang.org/x/tools/cmd/goimports@v0.31.0",
    "honnef.co/go/tools/cmd/staticcheck@v0.8.2",
    "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0",
    "cargo fetch --locked",
    "cargo fetch --locked --manifest-path capi/Cargo.toml",
  ]) {
    assert.ok(setup.includes(text), text);
  }
  const parsed = spawnSync(
    "bash",
    ["-n", join(root, ".github/workflows/gate-setup.sh")],
    { encoding: "utf8" },
  );
  assert.equal(parsed.status, 0, parsed.stderr);
});

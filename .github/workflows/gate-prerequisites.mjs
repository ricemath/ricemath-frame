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

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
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
  "aarch64-linux-gnu-gcc",
  "qemu-aarch64",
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
  "R",
  "Rscript",
  "gfortran",
  "fpm",
  "cobc",
];
const targets = [
  "aarch64-unknown-linux-gnu",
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
      cobc: "echo \"cobc (GnuCOBOL) 3.2.0\"",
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
    // The gate step runs tools/check_action_pins.py, so the sandbox gets the real script.
    mkdirSync(join(directory, "tools"), { recursive: true });
    copyFileSync(
      new URL("../../tools/check_action_pins.py", import.meta.url),
      join(directory, "tools/check_action_pins.py"),
    );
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
  ["pinned subpath", `      uses: owner/repo/path@${"b".repeat(40)} # v1\n`, 0],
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
  return spawnSync(
    "/bin/bash",
    ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`],
    { cwd: directory, encoding: "utf8", timeout: 30000 },
  );
}

function withReleaseCopies(mutate) {
  return sandbox((directory) => {
    for (const name of ["CITATION.cff", ".zenodo.json"])
      writeFileSync(join(directory, name), readFileSync(join(root, name)));
    mutate(directory);
    return runReleaseStep(directory);
  });
}

function editZenodo(directory, edit) {
  const zenodo = JSON.parse(readFileSync(join(directory, ".zenodo.json"), "utf8"));
  edit(zenodo);
  writeFileSync(join(directory, ".zenodo.json"), JSON.stringify(zenodo));
}

function appendCitation(directory, line) {
  const text = readFileSync(join(directory, "CITATION.cff"), "utf8").replace(/\s*$/, "");
  writeFileSync(join(directory, "CITATION.cff"), `${text}\n${line}\n`);
}

// Given the release files, when the gate step runs, then the real files pass.
test("release files: real CITATION.cff and .zenodo.json pass", () => {
  assert.equal(readFileSync(join(root, ".zenodo.json"), "utf8"), zenodoText);
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  assert.match(citation, /^cff-version: 1\.2\.0$/m);
  assert.match(citation, /^title: "ricemath-frame"$/m);
  assert.match(citation, /^license: "MIT OR Apache-2\.0"$/m);
  assert.doesNotMatch(citation, /^\s*(?:orcid|doi|date-released)\s*:/m);
  const result = runReleaseStep(root);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given a copy with a filled doi, when the step runs, then that file fails.
test("release files: filled doi in .zenodo.json fails", () => {
  const result = withReleaseCopies((directory) =>
    editZenodo(directory, (zenodo) => {
      zenodo.doi = "filled";
    }),
  );
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /release files: \.zenodo\.json doi must be empty/);
});

test("release files: filled doi in CITATION.cff fails", () => {
  const result = withReleaseCopies((directory) =>
    appendCitation(directory, 'doi: "filled"'),
  );
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /release files: CITATION\.cff doi must be absent or empty/);
});

for (const [label, mutate, status, pattern] of [
  ["empty doi passes", (directory) => appendCitation(directory, 'doi: ""'), 0, null],
  [
    "filled publication_date fails",
    (directory) => editZenodo(directory, (zenodo) => {
      zenodo.publication_date = "filled";
    }),
    1,
    /publication_date must be empty/,
  ],
  [
    "filled creator orcid fails",
    (directory) => editZenodo(directory, (zenodo) => {
      zenodo.creators[0].orcid = "filled";
    }),
    1,
    /orcid must be empty/,
  ],
  [
    "filled date-released fails",
    (directory) => appendCitation(directory, 'date-released: "filled"'),
    1,
    /date-released must be absent or empty/,
  ],
  ["invalid json fails", (directory) => writeFileSync(join(directory, ".zenodo.json"), "{"), 1, /is not JSON/],
  ["missing .zenodo.json fails", null, 1, /is missing/],
  [
    "different title fails",
    (directory) => editZenodo(directory, (zenodo) => {
      zenodo.title = "other";
    }),
    1,
    /title must equal/,
  ],
]) {
  test(`release files: ${label}`, () => {
    const result =
      mutate === null
        ? sandbox((directory) => {
            writeFileSync(join(directory, "CITATION.cff"), readFileSync(join(root, "CITATION.cff")));
            return runReleaseStep(directory);
          })
        : withReleaseCopies(mutate);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (pattern) assert.match(result.stderr, pattern);
  });
}

const packageMarker = 'step "crates.io package: file list and size"';

function runPackageStep(list, exitCode = 0) {
  const start = gate.indexOf(packageMarker);
  assert.notEqual(start, -1, "gate must check the crates.io package");
  const end = gate.indexOf('\nstep "', start + packageMarker.length);
  return sandbox((directory) => {
    writeFileSync(join(directory, "list.txt"), list);
    const stub = join(directory, "cargo");
    writeFileSync(stub, `#!/bin/sh\ncat "${join(directory, "list.txt")}"\nexit ${exitCode}\n`);
    chmodSync(stub, 0o755);
    return spawnSync(
      "/bin/bash",
      ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 30000,
        env: { ...process.env, PATH: `${directory}:${process.env.PATH}` },
      },
    );
  });
}

function repositoryList() {
  const cargoPath = `${process.env.HOME}/.cargo/bin:${process.env.PATH}`;
  const listed = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: root,
    encoding: "utf8",
    timeout: 30000,
    env: { ...process.env, PATH: cargoPath },
  });
  assert.equal(listed.status, 0, listed.stderr);
  return listed.stdout;
}

// Given the file list of this repository, when the package step runs, then it passes.
test("crates.io package: list of this repository passes", () => {
  const result = runPackageStep(repositoryList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

// Given an extra path, when the package step runs, then it fails and names the path.
test("crates.io package: extra path fails and is named", () => {
  const result = runPackageStep(`${repositoryList()}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path tools\/gate\.sh is not allowed/);
});

test("crates.io package: missing LICENSE-MIT fails", () => {
  const result = runPackageStep(repositoryList().replace(/^LICENSE-MIT\n/m, ""));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path LICENSE-MIT is not in the package/);
});

test("crates.io package: failing cargo fails", () => {
  const result = runPackageStep("src/lib.rs\n", 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed \(exit 1\)/);
});

// The release workflow check; it takes the workflow text so a test can feed a changed copy.
function checkRelease(release) {
  assert.match(release, /^name: release$/m);
  assert.match(release, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.doesNotMatch(release, /pull_request|schedule/);
  assert.doesNotMatch(release, /secrets\./);
  assert.match(release, /^permissions:\n {2}contents: read\n/m);
  const publish = release.slice(release.indexOf("\n  publish-crate:\n"));
  const check = release.slice(release.indexOf("\n  check:\n"), release.indexOf("\n  publish-crate:\n"));
  assert.equal(release.match(/id-token: write/g).length, 1);
  assert.doesNotMatch(check, /id-token/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.equal(release.match(/CARGO_REGISTRY_TOKEN/g).length, 1);
  assert.match(
    publish,
    /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\s*$/m,
  );
  assert.match(publish, /^ {8}id: exists$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.doesNotMatch(check, /bash \.github\/workflows\/gate-setup\.sh|tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  const uses = release.match(/uses: .*/g);
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /^uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # \S/);
  assert.match(release.split("\n")[0], /^# Publishes to crates\.io when a v\* tag is pushed\./);
}

// Given release.yml, when read, then it publishes only for a tag, by trusted publishing, with no stored token.
test("release.yml: tag trigger, id-token only in publish-crate, no stored token, pinned actions", () => {
  checkRelease(readFileSync(join(root, ".github/workflows/release.yml"), "utf8"));
});

// Given a copy with a stored token, or id-token in the check job, or no environment, when checked, then it fails.
test("release.yml: a stored token, id-token in check, or no environment fails", () => {
  const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const token = "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}";
  const secondStep = release + "      - name: other\n        run: echo\n        env:\n          " + token + "\n";
  assert.throws(() => checkRelease(secondStep));
  const checkIdToken = release.replace("    runs-on: ubuntu-24.04\n    steps:\n", "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n");
  assert.notEqual(checkIdToken, release);
  assert.throws(() => checkRelease(checkIdToken));
  const noEnvironment = release.replace("    environment: crates-io\n", "");
  assert.notEqual(noEnvironment, release);
  assert.throws(() => checkRelease(noEnvironment));
});

// Given ci.yml, when read, then it runs the setup, the tests and the gate.
test("ci.yml runs the gate and pins every action", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  for (const pattern of [
    /^name: gate$/m,
    /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n/m,
    /^permissions:\n {2}contents: read$/m,
    /^ {2}gate:$/m,
    /^ {4}runs-on: ubuntu-24\.04$/m,
    /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/,
    /rustup default 1\.100\.1/,
    /bash \.github\/workflows\/gate-setup\.sh/,
    /node --test \.github\/workflows\/gate-prerequisites\.mjs/,
    /nice -n 10 tools\/gate\.sh/,
  ])
    assert.match(ci, pattern);
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain/);
  const jobs = ci.split(/^jobs:\n/m)[1].split("\n").filter((line) => /^ {2}\w+:$/.test(line));
  assert.deepEqual(jobs, ["  gate:"]);
  const uses = ci.split("\n").filter((line) => /^\s*(-\s*)?uses:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses)
    assert.match(line, /uses:\s+\S+\/\S+@[0-9a-f]{40}\s+#\s+\S/);
  const result = checkWorkflow(ci);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given gate-setup.sh, when read, then it installs the prerequisite tools.
test("gate-setup.sh names the prerequisite installs", () => {
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
  const apt = setup.split("sudo apt-get install -y")[1].split("\n\n")[0].replace(/\\/g, "").split(/\s+/).filter(Boolean);
  assert.deepEqual(apt, [
    "build-essential",
    "gcc-aarch64-linux-gnu",
    "qemu-user",
    "clang-tidy",
    "cppcheck",
    "gcc-mingw-w64-x86-64",
    "gfortran",
    "gnucobol",
    "libffi-platypus-perl",
    "octave-dev",
    "libperl-critic-perl",
    "libtest2-suite-perl",
    "octave",
    "perl",
    "perltidy",
    "python3-pip",
    "r-base",
    "r-cran-testthat",
    "wine",
    "wine64",
  ]);
  for (const text of [
    "rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu",
    "sudo npm install --global typescript@5.9.3",
    "ruff==0.17.6",
    "fpm==0.14.0",
    "pytest==9.2.0",
    "miss_hit==0.9.44",
    "maturin==1.9.6",
    "setuptools==80.9.0",
    "wheel==0.45.1",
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
    "git ls-files '*/Cargo.lock'",
    'cargo fetch --locked --manifest-path "$(dirname "$lock")/Cargo.toml"',
  ])
    assert.ok(setup.includes(text), text);
  const parsed = spawnSync("bash", ["-n", join(root, ".github/workflows/gate-setup.sh")], {
    encoding: "utf8",
  });
  assert.equal(parsed.status, 0, parsed.stderr);
});

// Given a tool that tools/gate.sh requires, when the setup does not provide it, then this test names the tool.
test("gate-setup.sh provides every tool that tools/gate.sh requires", () => {
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
  const loop = gate.match(/for tool in ([^;]*?); do/s)[1].split(/[\s\\]+/).filter(Boolean);
  const required = [...new Set([...loop, "maturin"])];
  const image = new Set(["cargo", "rustup", "node", "go", "python3", "c++", "cc", "g++", "gcc", "perl", "prove"]);
  const provider = {
    "aarch64-linux-gnu-gcc": "gcc-aarch64-linux-gnu",
    "qemu-aarch64": "qemu-user",
    "clang-tidy": "clang-tidy",
    cppcheck: "cppcheck",
    gofumpt: "mvdan.cc/gofumpt@",
    goimports: "cmd/goimports@",
    "golangci-lint": "golangci-lint@",
    staticcheck: "cmd/staticcheck@",
    mh_lint: "miss_hit==",
    mh_metric: "miss_hit==",
    mh_style: "miss_hit==",
    mkoctfile: "octave-dev",
    octave: "octave",
    perlcritic: "libperl-critic-perl",
    perltidy: "perltidy",
    ruff: "ruff==",
    tsc: "typescript@",
    wine: "wine",
    "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
    eslint: "eslint@",
    prettier: "prettier@",
    maturin: "maturin==",
    R: "r-base",
    Rscript: "r-base",
    gfortran: "gfortran",
    fpm: "fpm==",
    cobc: "gnucobol",
  };
  for (const tool of required) {
    if (image.has(tool)) continue;
    assert.ok(provider[tool], `gate tool ${tool} has no known provider`);
    assert.ok(setup.includes(provider[tool]), `gate tool ${tool} is not installed by gate-setup.sh`);
  }
  for (const module of ["setuptools==", "wheel==", "pytest=="]) assert.ok(setup.includes(module), module);
});

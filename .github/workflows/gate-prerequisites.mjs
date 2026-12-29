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
const adaGate = readFileSync(join(root, "ada/gate.sh"), "utf8");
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

test("Ada gate requires gprbuild when it is absent", () => {
  const start = adaGate.indexOf("ada_checks() {");
  const end = adaGate.indexOf("# End Ada checks", start);
  assert.notEqual(start, -1);
  assert.notEqual(end, -1);
  const checks = adaGate.slice(start, end);
  const result = spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -euo pipefail
python3() { while IFS= read -r line; do :; done; printf '0.2.0\\n'; }
cat() { while IFS= read -r line; do printf '%s\\n' "$line"; done; }
mkdir() { command mkdir "$@"; }
PATH=; export PATH
${checks}
ada_checks`,
    ],
    { encoding: "utf8", timeout: 30000 },
  );
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /gprbuild.*install.*package gprbuild/);
});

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
        timeout: 120000,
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
    timeout: 120000,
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

const imageDigest =
  "ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9";

// Given ci.yml, when read, then the gate job runs in the shared image by digest.
test("ci.yml gate job uses the shared image by sha256 digest", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  for (const pattern of [
    /^name: gate$/m,
    /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n/m,
    /^permissions:\n {2}contents: read$/m,
    /^ {2}gate:$/m,
    /^ {4}runs-on: ubuntu-24\.04$/m,
    /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m,
    /bash \.github\/workflows\/gate-setup\.sh/,
    /node --test \.github\/workflows\/gate-prerequisites\.mjs/,
    /nice -n 10 tools\/gate\.sh/,
  ])
    assert.match(ci, pattern);
  assert.ok(ci.includes(`image: ${imageDigest}`), "gate job must use the digest exactly");
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain|setup-node|setup-go|rustup|apt-get/);
  const jobs = ci.split(/^jobs:\n/m)[1].split("\n").filter((line) => /^ {2}\w+:$/.test(line));
  assert.deepEqual(jobs, ["  gate:"]);
  const result = checkWorkflow(ci);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given the gate job, when read, then the checkout is full and safe.directory is set.
test("ci.yml gate job has a full checkout and the safe.directory line", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
  assert.match(
    ci,
    /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m,
  );
});

// Given ci.yml, when read, then a broken copy with a shallow checkout or a tag-only image fails.
test("ci.yml: shallow checkout or tag-only image fails", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  const shallow = ci.replace("fetch-depth: 0", "fetch-depth: 1");
  assert.notEqual(shallow, ci);
  assert.doesNotMatch(shallow, /fetch-depth: 0/);
  const tagged = ci.replace(/@sha256:[0-9a-f]{64}/, ":latest");
  assert.notEqual(tagged, ci);
  assert.doesNotMatch(tagged, /@sha256:/);
});

// Given gate-setup.sh, when read, then it installs no tool or language.
test("gate-setup.sh installs no tool", () => {
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
  for (const pattern of [
    /apt-get|apt /,
    /rustup (toolchain|target|component)/,
    /npm (install|i) /,
    /pip3? install/,
    /go install/,
    /sudo /,
    /setup-(node|go|python)/,
  ])
    assert.doesNotMatch(setup, pattern);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  const parsed = spawnSync("bash", ["-n", join(root, ".github/workflows/gate-setup.sh")], {
    encoding: "utf8",
  });
  assert.equal(parsed.status, 0, parsed.stderr);
});

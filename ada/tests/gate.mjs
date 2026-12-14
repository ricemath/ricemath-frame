import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

function run(prelude) {
  return spawnSync("bash", ["-c", `${prelude}\nsource ada/gate.sh`], {
    encoding: "utf8",
    timeout: 10000,
  });
}

test("Given no gprbuild, When Ada gate runs, Then all five steps skip", () => {
  const result = run(`command() {
    if [ "$1" = -v ] && [ "$2" = gprbuild ]; then return 1; fi
    builtin command "$@"
  }`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm).length, 5);
  for (const tool of [
    "gprbuild",
    "gnatformat",
    "gnatcheck",
    "gnatprove",
    "AUnit",
  ]) {
    assert.ok(result.stdout.includes(`SKIPPED: ${tool}`), tool);
  }
});

test("Given missing optional tools, When Ada gate runs, Then each skips once", () => {
  const result = run(`command() {
    if [ "$1" = -v ]; then
      case "$2" in
        gnatformat|gnatcheck|gnatprove) return 1;;
      esac
    fi
    builtin command "$@"
  }
  gprbuild() {
    case "$*" in *aunit_probe*) return 1;; esac
    return 0
  }
  nice() { shift 2; "$@"; }`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm).length, 4);
});

test("Given a failed Ada build, When gate runs, Then failure propagates", () => {
  const result = run(`gprbuild() { return 9; }
  nice() { shift 2; "$@"; }`);
  assert.equal(result.status, 9, result.stdout + result.stderr);
});

function sources() {
  return readdirSync("ada", { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => `${entry.parentPath}/${entry.name}`)
    .sort()
    .map((path) => [path, readFileSync(path).toString("hex")]);
}

test("Given AUnit and GNAT, When tests build and run, Then ada stays clean", (context) => {
  if (
    spawnSync("gprbuild", ["--version"]).error ||
    spawnSync("gprls", ["-P", "ada/ada_tests.gpr"]).status !== 0
  ) {
    context.skip("requires gprbuild and AUnit");
    return;
  }
  const before = sources();
  const result = spawnSync(
    "bash",
    [
      "-c",
      "nice -n 10 gprbuild -p -P ada/ada_tests.gpr -j2 && target/ada/bin/run_tests",
    ],
    { encoding: "utf8", timeout: 55000 },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(sources(), before);
});

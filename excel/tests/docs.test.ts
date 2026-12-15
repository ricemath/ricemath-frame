import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
const document = readFileSync(resolve(root, "docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(text: string, language: string): { content: string; line: number } {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "docs/excel.md: missing example marker");
  const fence = "```" + language + "\n";
  const opening = text.indexOf(fence, start);
  assert.ok(opening >= 0, `docs/excel.md: missing ${language} block`);
  const offset = opening + fence.length;
  const end = text.indexOf("```", offset);
  assert.ok(end >= 0, `docs/excel.md: unclosed ${language} block`);
  return { content: text.slice(offset, end), line: text.slice(0, offset).split("\n").length };
}

function compareOutput(text: string, actual: string): void {
  const expected = block(text, "text");
  const lines = expected.content.split("\n");
  const output = actual.split("\n");
  for (let i = 0; i < Math.max(lines.length, output.length); i++) {
    assert.equal(
      output[i],
      lines[i],
      `docs/excel.md: output differs at line ${String(expected.line + i)}`,
    );
  }
}

await test("Given the document, when the wasm example runs, then its output matches", (): void => {
  const wasm = process.env.RICEMATH_FRAME_WASM;
  assert.ok(wasm, "RICEMATH_FRAME_WASM must name the wasm target");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", resolve(root, "excel/examples/example.ts"), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given changed output lines, when compared, then the document line is named", (): void => {
  const expected = block(document, "text");
  const lines = expected.content.trimEnd().split("\n");
  for (const index of [0, lines.length - 1]) {
    const changed = [...lines];
    changed[index] = "changed cell";
    const text = document.replace(expected.content, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(text, expected.content);
      },
      {
        message: new RegExp(
          `docs/excel.md: output differs at line ${String(expected.line + index)}\\b`,
        ),
      },
    );
  }
  for (const actual of [lines.slice(0, -1).join("\n") + "\n", expected.content + "extra cell\n"]) {
    assert.throws((): void => {
      compareOutput(document, actual);
    }, /output differs at line \d+/);
  }
});

await test("Given the source block, when compared, then it equals the example source", (): void => {
  assert.equal(
    block(document, "ts").content,
    readFileSync(resolve(root, "excel/examples/example.ts"), "utf8"),
  );
});

await test("Given functions.json, when the document is read, then every ID has a table row", (): void => {
  const metadata = JSON.parse(
    readFileSync(resolve(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; parameters: { name: string }[] }[];
  };
  const headings = document.split("\n").filter((line: string): boolean => line.startsWith("### `"));
  const functionsAt = document.indexOf("\n## Functions\n");
  const errorsAt = document.indexOf("\n## Errors\n");
  assert.ok(functionsAt >= 0 && errorsAt > functionsAt, "missing Functions or Errors section");
  const body = document.slice(functionsAt, errorsAt);
  for (const fn of metadata.functions) {
    assert.ok(headings.includes(`### \`${fn.id}\``), `missing Excel function ${fn.id}`);
    const start = body.indexOf(`\n### \`${fn.id}\`\n`);
    const next = body.indexOf("\n### ", start + 1);
    const section = body.slice(start, next < 0 ? undefined : next);
    assert.ok(section.includes(`=FRAME.${fn.id}(`), `${fn.id}: missing call`);
    for (const param of fn.parameters)
      assert.ok(section.includes(`\`${param.name}\``), `${fn.id}: ${param.name}`);
  }
});

await test("Given the document, when read, then sections and owner sideload steps are present", (): void => {
  for (const section of [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Accuracy",
    "## Release notes",
    "## Help",
    "## Technical notes",
    "### Build and sideload the Office add-in",
    "### How it works",
    "### Lint and tests",
  ]) {
    assert.ok(document.includes(`\n${section}\n`), `missing section ${section}`);
  }
  assert.doesNotMatch(document, /\bTODO\b/);
  assert.match(document, /Owner steps \(not run by the gate\)/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
});

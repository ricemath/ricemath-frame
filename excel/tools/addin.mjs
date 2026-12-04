import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  const matrix = type === "R" || type.endsWith("[][]");
  const base = matrix ? (type === "R" ? "number" : type.slice(0, -4)) : type;
  if (!["number", "N", "boolean", "string"].includes(base)) fail(`Unsupported type ${type}`);
  return { type: base === "N" ? "number" : base, dimensionality: matrix ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([\w\[\]]+)/g,
    )) {
      const [, block, symbol, args, result] = match;
      const lines = block
        .replace(/\s+(@(?:customfunction|param|returns?)\b)/g, "\n$1")
        .split("\n")
        .map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const tag = lines.find((line) => line.startsWith("@customfunction "));
      if (!tag) continue;
      const id = tag.split(/\s+/)[1];
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args
        .split(",")
        .map((a) => a.trim())
        .filter(Boolean)
        .map((arg) => {
          const [name, type] = arg.split(":").map((s) => s.trim());
          const text = lines
            .find((line) => line.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      if (symbol.toUpperCase() !== id || functions.some((f) => f.id === id))
        fail(`${id}: invalid or duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions: functions.sort((a, b) => a.id.localeCompare(b.id, "en")) };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = resolve(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, expected);
    return;
  }
  const actual = existsSync(path) ? readFileSync(path, "utf8") : "";
  const lines = expected.split("\n"),
    old = actual.split("\n");
  const index = lines.findIndex((line, i) => line !== old[i]);
  if (index !== -1 || actual !== expected) {
    const at = index < 0 ? lines.length : index;
    const id =
      lines
        .slice(0, at + 1)
        .reverse()
        .find((line) => line.includes('"id":')) ?? data.functions[0].id;
    fail(`${id.trim()}: functions.json differs at line ${at + 1}`);
  }
}
// A deliberately restricted XML reader: no DTD, external entities, or processing instructions.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const clean = xml.replace(/^<\?xml[^?]*\?>\s*/, "").replace(/<!--([\s\S]*?)-->/g, (_, body) => {
    if (body.includes("--") || body.endsWith("-")) fail("Malformed XML comment");
    return "";
  });
  for (const token of clean.match(/<[^>]*>|[^<]+|</g) ?? []) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const end = token.match(/^<\/([A-Za-z_][\w:.-]*)\s*>$/);
    if (end) {
      if (stack.pop() !== end[1]) fail("Malformed XML closing tag");
      continue;
    }
    const start = token.match(
      /^<([A-Za-z_][\w:.-]*)((?:\s+[A-Za-z_][\w:.-]*\s*=\s*"[^"<>]*")*)\s*(\/?)>$/,
    );
    if (!start) fail("Malformed XML tag");
    if (!stack.length) roots++;
    const attrs = Object.fromEntries(
      [...start[2].matchAll(/([A-Za-z_][\w:.-]*)\s*=\s*"([^"<>]*)"/g)].map((m) => [m[1], m[2]]),
    );
    if (
      Object.keys(attrs).length !== [...start[2].matchAll(/([A-Za-z_][\w:.-]*)\s*=/g)].length ||
      Object.values(attrs).some((v) => /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(v))
    )
      fail("Malformed XML attributes");
    elements.push({ name: start[1], attrs });
    if (!start[3]) stack.push(start[1]);
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  return elements;
}
const resources = new Map([
  ["/excel/src/functions.html", "excel/src/functions.html"],
  ["/excel/src/register.js", "excel/src/register.ts"],
  ["/excel/generated/functions.json", "excel/generated/functions.json"],
]);
function checkManifest() {
  const xml = read("excel/manifest.xml"),
    elements = xmlElements(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Manifest Id must be a GUID");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`))
    fail("Manifest Version differs from package.json");
  const strings = elements.filter((e) => e.name === "bt:String");
  const namespace = xml.match(/<Namespace\s+resid="([^"]+)"\s*\/>/)?.[1];
  if (!strings.some((e) => e.attrs.id === namespace && e.attrs.DefaultValue === "FRAME"))
    fail("Manifest namespace must be FRAME");
  const urls = elements
    .filter((e) => e.name === "bt:Url" || (e.name === "SourceLocation" && e.attrs.DefaultValue))
    .map((e) => e.attrs.DefaultValue);
  for (const url of urls) {
    const u = new URL(url),
      source = resources.get(u.pathname);
    if (u.origin !== "https://localhost:3000" || !source || !existsSync(resolve(root, source)))
      fail(`Missing manifest resource: ${url}`);
  }
  for (const e of elements)
    if (e.attrs.resid && !elements.some((r) => r.attrs.id === e.attrs.resid))
      fail(`Missing manifest resource id: ${e.attrs.resid}`);
  if (!urls.length) fail("Manifest has no resources");
}
function build(out) {
  checkManifest();
  functionsJson(true);
  if (!out) fail("Usage: build <out>");
  const dest = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc failed");
  const copy = (from, to = from) => {
    const path = resolve(dest, to);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(resolve(root, from), path);
  };
  for (const file of [
    "wasm/js/frame.js",
    "wasm/js/frame.d.ts",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(file);
  const wasm = "target/wasm/ricemath_frame_wasm.wasm";
  if (existsSync(resolve(root, wasm))) copy(wasm, "excel/src/ricemath_frame_wasm.wasm");
  else process.stdout.write("SKIPPED: wasm module is not built; add-in module copy\n");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  process.stderr.write(`${error.message}\n`);
  process.exitCode = 1;
}

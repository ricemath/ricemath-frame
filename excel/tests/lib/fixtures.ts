import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): bigint {
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export async function records(
  path: string,
  precision = "f64",
): Promise<(readonly [number, string, number[], number[], number])[]> {
  return (await readFile(path, "utf8"))
    .split("\n")
    .filter((line): boolean => line.startsWith(`R\t${precision}\t`))
    .map((line) => {
      const [, , fn, id, args, out, status] = line.split("\t");
      assert.ok(id && args && out && status);
      return [Number(fn), id, numbers(args), numbers(out), Number(status)] as const;
    });
}
export async function fixtureRows(results: string): Promise<string[][]> {
  const sources = new Set(
    (await records(results, "f32")).map(([, id]): string => id.split(":")[0] ?? ""),
  );
  sources.delete("probe");
  const rows: string[][] = [];
  for (const source of sources) {
    for (const path of [source, source.replace("_f32.tsv", ".tsv")]) {
      const base = new URL("../../../wasm/examples/", import.meta.url);
      const text = await readFile(new URL(path, base), "utf8");
      const values = text
        .split("\n")
        .filter((line): boolean => !!line && line[0] !== "#" && !line.startsWith("function\t"));
      assert.ok(values.length);
      if (!path.includes("_f32")) rows.push(...values.map((line): string[] => line.split("\t")));
    }
  }
  return rows;
}

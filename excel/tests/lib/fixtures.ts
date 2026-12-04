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
): Promise<{ fn: number; id: string; args: number[]; out: number[]; status: number }[]> {
  return (await readFile(path, "utf8"))
    .split("\n")
    .filter((line): boolean => line.startsWith(`R\t${precision}\t`))
    .map((line) => {
      const c = line.split("\t");
      const [, , fn, id, args, out, status] = c;
      assert.ok(id && args && out && status && c.length === 8);
      return {
        fn: Number(fn),
        id: id,
        args: numbers(args),
        out: numbers(out),
        status: Number(status),
      };
    });
}
export async function fixtureRows(results: string): Promise<string[][]> {
  const sources = new Set(
    (await records(results, "f32")).map((row): string => row.id.split(":")[0] ?? ""),
  );
  sources.delete("probe");
  const rows: string[][] = [];
  for (const source of sources) {
    for (const path of [source, source.replace("_f32.tsv", ".tsv")]) {
      const text = await readFile(
        new URL(`../../../wasm/examples/${path}`, import.meta.url),
        "utf8",
      );
      const values = text
        .split("\n")
        .filter(
          (line): boolean => !!line && !line.startsWith("#") && !line.startsWith("function\t"),
        );
      assert.ok(values.length);
      if (!path.includes("_f32")) rows.push(...values.map((line): string[] => line.split("\t")));
    }
  }
  return rows;
}

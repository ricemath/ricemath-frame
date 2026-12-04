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
): Promise<{ fn: number; id: string; args: number[]; out: number[]; status: number }[]> {
  return (await readFile(path, "utf8"))
    .split("\n")
    .filter((line): boolean => line.startsWith("R\tf64\t"))
    .map((line) => {
      const c = line.split("\t");
      assertFields(c);
      return {
        fn: Number(c[2]),
        id: c[3]!,
        args: numbers(c[4]!),
        out: numbers(c[5]!),
        status: Number(c[6]),
      };
    });
}
function assertFields(c: string[]): void {
  if (c.length !== 8) throw new Error("Malformed native result record");
}
export async function fixtureRows(): Promise<string[][]> {
  const names = [
    "fixtures/values",
    ...[
      "diagram_deflection",
      "diagram_loads",
      "geometric",
      "p_delta",
      "frame_prescribed",
      "timoshenko",
      "semi_rigid",
      "truss_imposed",
    ].map((name): string => `data/${name}`),
  ];
  const files = await Promise.all(
    names
      .flatMap((name): string[] => [name, `${name}_f32`])
      .map(async (name): Promise<string[][]> =>
        (await readFile(new URL(`../../../tests/${name}.tsv`, import.meta.url), "utf8"))
          .split("\n")
          .filter(
            (line): boolean =>
              line.length > 0 && !line.startsWith("#") && !line.startsWith("function\t"),
          )
          .map((line): string[] => line.split("\t")),
      ),
  );
  return files.flat();
}

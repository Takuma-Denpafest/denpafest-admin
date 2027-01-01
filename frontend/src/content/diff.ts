import { diffArrays } from "diff";

/** 並びを見比べて、`values` のうち `other` にないものに印を付ける。 */
export function markChanged(values: string[], other: string[]): boolean[] {
  return diffArrays(other, values)
    .filter(({ removed }) => !removed)
    .flatMap(({ value, added }) => value.map(() => added));
}

const words = new Intl.Segmenter("ja", { granularity: "word" });

/** 文を単語で見比べて、`other` と違うところと同じところに分ける。 */
export function splitChanged(text: string, other: string): { text: string; changed: boolean }[] {
  const [segments, others] = [text, other].map((value) =>
    Array.from(words.segment(value), ({ segment }) => segment),
  ) as [string[], string[]];
  const changed = markChanged(segments, others);
  const parts: { text: string; changed: boolean }[] = [];
  segments.forEach((segment, i) => {
    const last = parts.at(-1);
    if (last && last.changed === changed[i]) last.text += segment;
    else parts.push({ text: segment, changed: changed[i] ?? false });
  });
  return parts;
}

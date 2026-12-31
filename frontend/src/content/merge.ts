import { clone, type DescMessage, type MessageShape, toJson } from "@bufbuild/protobuf";

type Merged<Desc extends DescMessage> = {
  content: MessageShape<Desc>;
  /** 同じ項目を別の内容に変えていて、選んでもらう必要がある項目（localName） */
  conflicts: string[];
};

/**
 * 編集を始めたときの内容から、自分と相手がそれぞれ変えた項目を合わせる。
 *
 * 項目は、名前や営業日時といったまとまりで比べる。ぶつかった項目は相手の内容にしておく。
 */
export function merge<Desc extends DescMessage>(
  schema: Desc,
  opened: MessageShape<Desc>,
  mine: MessageShape<Desc>,
  theirs: MessageShape<Desc>,
): Merged<Desc> {
  const conflicts = changedFields(schema, opened, mine).filter(
    (field) =>
      changedFields(schema, opened, theirs).includes(field) &&
      changedFields(schema, mine, theirs).includes(field),
  );
  const chosen = changedFields(schema, opened, mine).filter((field) => !conflicts.includes(field));
  return { content: take(schema, theirs, mine, chosen), conflicts };
}

/** `target` のうち、選んだ項目だけを `source` の内容にする。 */
export function take<Desc extends DescMessage>(
  schema: Desc,
  target: MessageShape<Desc>,
  source: MessageShape<Desc>,
  fields: string[],
) {
  const result = clone(schema, target);
  const values = source as Record<string, unknown>;
  return Object.assign(result, Object.fromEntries(fields.map((field) => [field, values[field]])));
}

/** 内容の違う項目（localName）をprotoの順に返す。 */
export function changedFields<Desc extends DescMessage>(
  schema: Desc,
  a: MessageShape<Desc>,
  b: MessageShape<Desc>,
) {
  // JSONにすると、値のない項目と順番がそろうので、そのまま比べられる。
  const [left, right] = [a, b].map((message) => toJson(schema, message) as Record<string, unknown>);
  return schema.fields
    .filter(
      ({ jsonName }) => JSON.stringify(left?.[jsonName]) !== JSON.stringify(right?.[jsonName]),
    )
    .map((field) => field.localName);
}

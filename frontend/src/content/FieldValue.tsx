import { cn } from "cn";
import { markChanged, splitChanged } from "./diff";
import type { ContentField } from "./fields";

const tones = {
  removed: { tag: "del", className: "bg-diff-removed" },
  added: { tag: "ins", className: "bg-diff-added" },
  /** どちらが前でもない、2つの案の違い */
  different: { tag: "mark", className: "bg-diff-different" },
} as const;

type Props<Content> = {
  field: ContentField<Content>;
  content?: Content;
  /** 見比べる相手。違うところに色を付ける。 */
  compare?: { to: Content; tone: keyof typeof tones };
};

/** 値がないときは、読み込み漏れと区別できるように「なし」と出す。 */
export function FieldValue<Content>({ field, content, compare }: Props<Content>) {
  const tone = compare && tones[compare.tone];
  const Tag = tone?.tag ?? "span";
  const highlight = cn(
    "rounded-sm box-decoration-clone text-foreground no-underline",
    tone?.className,
  );

  if (field.items) {
    const items = content ? field.items(content) : [];
    if (items.length === 0) return <None />;
    const changed =
      compare &&
      markChanged(
        items.map(({ key }) => key),
        field.items(compare.to).map(({ key }) => key),
      );
    return (
      <ul className={field.className}>
        {items.map(({ key, node }, index) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: 表示だけで、同じ内容の行もある
          <li key={`${key} ${index}`}>
            {changed?.[index] ? (
              <Tag className={cn(highlight, "-mx-1 block w-fit px-1 py-0.5")}>{node}</Tag>
            ) : (
              node
            )}
          </li>
        ))}
      </ul>
    );
  }

  const text = content ? field.text(content) : "";
  if (!text) return <None />;
  return (
    <div className="whitespace-pre-line wrap-anywhere">
      {compare
        ? splitChanged(text, field.text(compare.to)).map((part, index) =>
            part.changed ? (
              // biome-ignore lint/suspicious/noArrayIndexKey: 表示だけで、並びは変わらない
              <Tag key={index} className={cn(highlight, "py-0.5")}>
                {part.text}
              </Tag>
            ) : (
              part.text
            ),
          )
        : text}
    </div>
  );
}

function None() {
  return <span className="text-muted-foreground">なし</span>;
}

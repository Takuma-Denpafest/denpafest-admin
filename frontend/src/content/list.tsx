import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { type LiveState, PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { liveStateLabels } from "./labels";

const statuses = { draft: PublishStatus.DRAFT, published: PublishStatus.PUBLISHED };

/** 出展、企画、お知らせの一覧の、URLに残す条件 */
export type ListSearch = { q?: string; status?: keyof typeof statuses };

export function parseListSearch({ q, status }: Record<string, unknown>): ListSearch {
  return {
    ...(typeof q === "string" && q && { q }),
    ...((status === "draft" || status === "published") && { status }),
  };
}

/** 空白で区切った語をすべて含み、選んだ状態のものか */
export function matches(search: ListSearch, texts: string[], status: PublishStatus) {
  const text = texts.join("\n").toLowerCase();
  const words = (search.q ?? "").toLowerCase().split(/\s+/).filter(Boolean);
  return (
    words.every((word) => text.includes(word)) &&
    (!search.status || status === statuses[search.status])
  );
}

type FiltersProps = {
  search: ListSearch;
  /** 「団体、場所で検索」など */
  placeholder: string;
  onChange: (search: ListSearch) => void;
};

export function ListFilters({ search, placeholder, onChange }: FiltersProps) {
  return (
    <div className="flex flex-wrap gap-3">
      <Input
        type="search"
        aria-label={placeholder}
        placeholder={placeholder}
        className="sm:max-w-xs"
        value={search.q ?? ""}
        onChange={(event) => onChange({ ...search, q: event.target.value || undefined })}
      />
      <NativeSelect
        aria-label="状態で絞り込み"
        value={search.status ?? ""}
        onChange={(event) =>
          onChange({
            ...search,
            status: (event.target.value || undefined) as ListSearch["status"],
          })
        }
      >
        <NativeSelectOption value="">すべての状態</NativeSelectOption>
        <NativeSelectOption value="draft">下書き</NativeSelectOption>
        <NativeSelectOption value="published">公開</NativeSelectOption>
      </NativeSelect>
    </div>
  );
}

/** 条件に合うものがないとき */
export function NoMatch({ noun, onClear }: { noun: string; onClear: () => void }) {
  return (
    <div className="flex flex-col items-start gap-3">
      <p>条件に合う{noun}はありません。</p>
      <Button variant="outline" onClick={onClear}>
        条件を解除
      </Button>
    </div>
  );
}

type StatusProps = {
  status: PublishStatus;
  liveState: LiveState;
  /** 公開に足りないもの。「営業時間が未入力」など */
  missing?: string | false;
};

export function StatusCell({ status, liveState, missing }: StatusProps) {
  if (status !== PublishStatus.DRAFT) {
    return <span className="@max-md:whitespace-normal">{liveStateLabels[liveState]}</span>;
  }
  return (
    <div className="flex items-center gap-2">
      <Badge variant="outline">下書き</Badge>
      {missing && <span className="text-sm text-muted-foreground @max-md:hidden">{missing}</span>}
    </div>
  );
}

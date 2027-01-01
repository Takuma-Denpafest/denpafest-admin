import { Link } from "@tanstack/react-router";
import { ArrowRightIcon } from "lucide-react";
import { FormSection } from "@/components/FormSection";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { formatDay } from "@/content/dates";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import type { Hours, Plans, Times } from "./adjust";
import type { Review, ReviewRow } from "./useReview";

const planLabels: Record<keyof Plans, string> = {
  keep: "そのまま",
  trim: "縮める",
  stretch: "広げる",
};

const format = ({ startsAt, endsAt }: Times) => `${startsAt}〜${endsAt}`;

type Props = { review: Review; from: string; next: Hours & { date: string } };

/** 開催日の日時を変えると影響するもの。影響がなければ何も出さない。 */
export function ReviewSection({ review, from, next }: Props) {
  const { dateChanged, hoursChanged, uses, rows } = review;
  if (uses.length === 0 || (!dateChanged && !hoursChanged)) return null;
  const manual = rows.filter(({ plans }) => !plans.keep && !plans.trim);
  const outside = rows.filter(({ plans }) => plans.trim);
  const stretchable = rows.filter(({ plans }) => plans.keep && plans.stretch);
  const group = { review, next };
  return (
    <FormSection title="営業時間と企画の時刻">
      {dateChanged && (
        <div>
          <p>
            次の{uses.length}件の日付が、{formatDay(from)}から{formatDay(next.date)}に変わります。
          </p>
          <p className="text-sm text-muted-foreground">
            {uses.map(({ name, organizationName }) => `${name}（${organizationName}）`).join("、")}
          </p>
        </div>
      )}
      {hoursChanged && (
        <>
          {manual.length + outside.length + stretchable.length === 0 && (
            <p>直す必要のある時刻はありません。</p>
          )}
          <Group
            {...group}
            title="新しい開場時間と重ならないもの"
            rows={manual}
            className="text-warning"
          />
          <Group {...group} title="新しい開場時間からはみ出すもの" rows={outside} />
          <Group {...group} title="開場や閉場に合わせて広げられるもの" rows={stretchable} bulk />
        </>
      )}
    </FormSection>
  );
}

type GroupProps = {
  review: Review;
  next: Hours;
  title: string;
  rows: ReviewRow[];
  className?: string;
  /** まとめて選ぶボタンを出す */
  bulk?: boolean;
};

function Group({ review, next, title, rows, className, bulk }: GroupProps) {
  if (rows.length === 0) return null;
  const keys = rows.map(({ key }) => key);
  return (
    <section>
      <div className="flex flex-wrap items-center gap-2 border-b pb-2">
        <h3 className={`mr-auto font-medium ${className ?? ""}`}>
          {title}（{rows.length}件）
        </h3>
        {bulk && rows.length > 1 && (
          <>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => review.choose(keys, { plan: "stretch" })}
            >
              すべて広げる
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => review.choose(keys, { plan: "keep" })}
            >
              すべてそのまま
            </Button>
          </>
        )}
      </div>
      <ul className="divide-y">
        {rows.map((row) => (
          <Row key={row.key} row={row} next={next} review={review} />
        ))}
      </ul>
    </section>
  );
}

function Row({ row, next, review }: { row: ReviewRow; next: Hours; review: Review }) {
  const { key, kind, use, times, plans, choice } = row;
  const { name, organizationName, status } = use;
  const label = `「${name}」の${format(times)}`;
  const manual = choice.plan === "manual" ? choice.times : undefined;
  const reversed = manual?.startsAt && manual.endsAt && manual.endsAt <= manual.startsAt;
  const setManual = (part: Partial<Times>) =>
    manual && review.choose([key], { plan: "manual", times: { ...manual, ...part } });

  return (
    <li className="flex flex-wrap items-center gap-x-4 gap-y-2 py-3">
      <div className="min-w-0 flex-1 basis-52">
        <div className="flex items-center gap-2">
          <Link
            from="/$year"
            to={kind === "booths" ? "/$year/booths/$id" : "/$year/events/$id"}
            params={(prev) => ({ ...prev, id: use.sessions?.id ?? "" })}
            target="_blank"
            className="truncate underline decoration-border underline-offset-4"
            title={name}
          >
            {name}
          </Link>
          {status === PublishStatus.DRAFT && <Badge variant="outline">下書き</Badge>}
        </div>
        <div className="truncate text-sm text-muted-foreground">{organizationName}</div>
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <span className="tabular-nums">{format(times)}</span>
        <ArrowRightIcon aria-hidden className="size-4 text-muted-foreground" />
        <NativeSelect
          aria-label={`${label}の直し方`}
          className="w-full sm:w-52"
          value={choice.plan}
          onChange={({ target }) => {
            const plan = target.value as keyof Plans | "manual";
            review.choose(
              [key],
              plan === "manual"
                ? { plan, times: plans.trim ?? plans.keep ?? { startsAt: "", endsAt: "" } }
                : { plan },
            );
          }}
        >
          {(["keep", "trim", "stretch"] as const).map((plan) => {
            const times = plans[plan];
            return (
              times && (
                <NativeSelectOption key={plan} value={plan}>
                  {format(times)}（{planLabels[plan]}）
                </NativeSelectOption>
              )
            );
          })}
          <NativeSelectOption value="manual">手で入力</NativeSelectOption>
        </NativeSelect>
        {manual && (
          <div className="flex items-center gap-2">
            <Input
              type="time"
              required
              className="w-28"
              aria-label={`${label}の新しい開始`}
              min={next.opensAt}
              max={next.closesAt}
              value={manual.startsAt}
              onChange={(event) => setManual({ startsAt: event.target.value })}
            />
            〜
            <Input
              type="time"
              required
              className="w-28"
              aria-label={`${label}の新しい終了`}
              min={next.opensAt}
              max={next.closesAt}
              aria-invalid={!!reversed}
              value={manual.endsAt}
              onChange={(event) => setManual({ endsAt: event.target.value })}
            />
          </div>
        )}
      </div>
      {reversed && <FieldError className="w-full">開始より後の時刻にしてください。</FieldError>}
    </li>
  );
}

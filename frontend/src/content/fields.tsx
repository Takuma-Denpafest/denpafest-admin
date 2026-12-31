import { useQuery } from "@connectrpc/connect-query";
import type { ReactNode } from "react";
import { publishStatusLabels } from "@/booth/labels";
import type { BoothContent, BoothSession } from "@/gen/denpafest/admin/v1/booth_pb";
import {
  type FestivalDayContent,
  FestivalDayService,
} from "@/gen/denpafest/admin/v1/festival_day_pb";
import { type LocationContent, LocationService } from "@/gen/denpafest/admin/v1/location_pb";
import type { OrganizationContent } from "@/gen/denpafest/admin/v1/organization_pb";
import type { SyncSettings } from "@/gen/denpafest/admin/v1/sync_pb";
import { Photo } from "@/image/Photo";
import { organizationTypeLabels } from "@/organization/labels";
import { formatDay } from "./dates";

/** 画面に出す項目。`key` はprotoの項目のlocalName */
export type ContentField<Content> = {
  key: keyof Content & string;
  label: string;
  show: (content: Content) => ReactNode;
};

export const locationFields: ContentField<LocationContent>[] = [
  { key: "name", label: "名前", show: ({ name }) => name },
];

export const festivalDayFields: ContentField<FestivalDayContent>[] = [
  { key: "date", label: "日付", show: ({ date }) => formatDay(date) },
  { key: "opensAt", label: "開場", show: ({ opensAt }) => opensAt },
  { key: "closesAt", label: "閉場", show: ({ closesAt }) => closesAt },
];

export const organizationFields: ContentField<OrganizationContent>[] = [
  { key: "name", label: "団体名", show: ({ name }) => name },
  { key: "type", label: "種類", show: ({ type }) => organizationTypeLabels[type] },
];

export const syncSettingsFields: ContentField<SyncSettings>[] = [
  { key: "intervalMinutes", label: "間隔", show: ({ intervalMinutes }) => `${intervalMinutes}分` },
  { key: "endpoint", label: "エンドポイント", show: ({ endpoint }) => endpoint },
  { key: "bucket", label: "バケット", show: ({ bucket }) => bucket },
];

export function formatPrice(price: number) {
  return `${price.toLocaleString("ja-JP")}円`;
}

/** 出展の項目。場所と開催日は、IDの代わりに今の名前で見せる。 */
export function useBoothFields(): ContentField<BoothContent>[] {
  const days = useQuery(FestivalDayService.method.listFestivalDays).data?.items;
  const locations = useQuery(LocationService.method.listLocations).data?.items;

  const dayName = (id: string) => {
    if (!days) return "";
    const date = days.find((day) => day.id === id)?.content?.date;
    return date ? formatDay(date) : "削除された開催日";
  };
  const locationName = (id: string) => {
    if (!id) return "未定";
    if (!locations) return "";
    return locations.find((location) => location.id === id)?.content?.name ?? "削除された場所";
  };

  const byDay = (a: BoothSession, b: BoothSession) => {
    const order = ({ festivalDayId, startsAt }: BoothSession) =>
      `${days?.find(({ id }) => id === festivalDayId)?.content?.date} ${startsAt}`;
    return order(a).localeCompare(order(b));
  };

  return [
    { key: "name", label: "名前", show: ({ name }) => name },
    { key: "status", label: "状態", show: ({ status }) => publishStatusLabels[status] },
    { key: "description", label: "紹介文", show: ({ description }) => description },
    { key: "locationId", label: "場所", show: ({ locationId }) => locationName(locationId) },
    {
      key: "sessions",
      label: "営業時間",
      show: ({ sessions }) =>
        sessions.length > 0 && (
          <ul className="tabular-nums">
            {sessions.toSorted(byDay).map(({ festivalDayId, startsAt, endsAt }) => (
              <li key={`${festivalDayId} ${startsAt} ${endsAt}`}>
                {dayName(festivalDayId)} {startsAt}〜{endsAt}
              </li>
            ))}
          </ul>
        ),
    },
    {
      key: "imageIds",
      label: "写真",
      show: ({ imageIds }) =>
        imageIds.length > 0 && (
          <ul className="flex flex-wrap gap-2">
            {imageIds.map((id, index) => (
              <li key={id}>
                <Photo id={id} alt={`${index + 1}枚目の写真`} className="aspect-4/3 w-24" />
              </li>
            ))}
          </ul>
        ),
    },
    {
      key: "menu",
      label: "メニュー",
      show: ({ menu }) =>
        menu.length > 0 && (
          <ul className="flex flex-col gap-1">
            {menu.map(({ name, price, description, imageId }, index) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: 表示だけで、並びは変わらない
              <li key={index} className="flex gap-2">
                {imageId && (
                  <Photo id={imageId} alt={`${name}の写真`} className="size-12 shrink-0" />
                )}
                <div className="min-w-0">
                  {name} <span className="tabular-nums">{formatPrice(price)}</span>
                  {description && (
                    <span className="block text-sm text-muted-foreground">{description}</span>
                  )}
                </div>
              </li>
            ))}
          </ul>
        ),
    },
  ];
}

/** 値がないときは、読み込み漏れと区別できるように「なし」と出す。 */
export function FieldValue<Content>(props: { field: ContentField<Content>; content?: Content }) {
  const { field, content } = props;
  const value = content && field.show(content);
  if (value === false || value === "" || value === undefined) {
    return <span className="text-muted-foreground">なし</span>;
  }
  return <div className="whitespace-pre-line wrap-anywhere">{value}</div>;
}

/** 編集できないときの見せ方 */
export function ContentView<Content>(props: { fields: ContentField<Content>[]; content: Content }) {
  return (
    <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-3">
      {props.fields.map((field) => (
        <div key={field.key} className="contents">
          <dt className="text-muted-foreground">{field.label}</dt>
          <dd>
            <FieldValue field={field} content={props.content} />
          </dd>
        </div>
      ))}
    </dl>
  );
}

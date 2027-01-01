import { useQuery } from "@connectrpc/connect-query";
import type { ReactNode } from "react";
import { useSession } from "@/auth/session";
import { ColorChip } from "@/components/ColorChip";
import type { BoothContent } from "@/gen/denpafest/admin/v1/booth_pb";
import type { BusContent, BusDirection } from "@/gen/denpafest/admin/v1/bus_pb";
import type { PublishStatus, Session } from "@/gen/denpafest/admin/v1/content_pb";
import type { EventContent } from "@/gen/denpafest/admin/v1/event_pb";
import {
  type FestivalDayContent,
  FestivalDayService,
} from "@/gen/denpafest/admin/v1/festival_day_pb";
import type { FestivalContent } from "@/gen/denpafest/admin/v1/festival_pb";
import type { KaraokeContent } from "@/gen/denpafest/admin/v1/karaoke_pb";
import { type LocationContent, LocationService } from "@/gen/denpafest/admin/v1/location_pb";
import type { NewsContent } from "@/gen/denpafest/admin/v1/news_pb";
import {
  type OrganizationContent,
  OrganizationService,
} from "@/gen/denpafest/admin/v1/organization_pb";
import type { SponsorContent } from "@/gen/denpafest/admin/v1/sponsor_pb";
import type { ImageTotal } from "@/gen/denpafest/admin/v1/storage_pb";
import type { SyncSettings } from "@/gen/denpafest/admin/v1/sync_pb";
import { Photo } from "@/image/Photo";
import { addSeconds, formatDuration, schedule } from "@/karaoke/duration";
import { organizationTypeLabels } from "@/organization/labels";
import { formatSize } from "@/storage/size";
import { formatDay } from "./dates";
import { FieldValue } from "./FieldValue";
import { publishStatusLabels } from "./labels";

/** 画面に出す項目。`key` はprotoの項目のlocalName */
export type ContentField<Content> = {
  key: keyof Content & string;
  label: string;
} & (
  | { text: (content: Content) => string; items?: undefined }
  | {
      /** `key` が同じものは、同じ内容とみなして見比べる。 */
      items: (content: Content) => { key: string; node: ReactNode }[];
      className: string;
    }
);

export const locationFields: ContentField<LocationContent>[] = [
  { key: "name", label: "名前", text: ({ name }) => name },
];

export const festivalDayFields: ContentField<FestivalDayContent>[] = [
  { key: "date", label: "日付", text: ({ date }) => formatDay(date) },
  { key: "opensAt", label: "開場", text: ({ opensAt }) => opensAt },
  { key: "closesAt", label: "閉場", text: ({ closesAt }) => closesAt },
  {
    key: "timetable",
    label: "タイムテーブル",
    className: "flex flex-col gap-1",
    items: ({ timetable }) =>
      timetable.map(({ startsAt, label, color }) => ({
        key: JSON.stringify([startsAt, label, color]),
        node: (
          <span className="flex items-center gap-2">
            <ColorChip color={color} />
            <span className="tabular-nums">{startsAt}</span>
            <span className="min-w-0 wrap-anywhere">{label}</span>
          </span>
        ),
      })),
  },
];

export const festivalFields: ContentField<FestivalContent>[] = [
  { key: "edition", label: "第何回", text: ({ edition }) => `第${edition}回` },
  { key: "name", label: "名称", text: ({ name }) => name },
  { key: "theme", label: "テーマ", text: ({ theme }) => theme },
  {
    key: "themeDescription",
    label: "テーマの説明",
    text: ({ themeDescription }) => themeDescription,
  },
  {
    key: "greetingStudent",
    label: "学生代表の挨拶",
    text: ({ greetingStudent }) => greetingStudent,
  },
  {
    key: "greetingPrincipal",
    label: "校長の挨拶",
    text: ({ greetingPrincipal }) => greetingPrincipal,
  },
];

export const organizationFields: ContentField<OrganizationContent>[] = [
  { key: "name", label: "団体名", text: ({ name }) => name },
  { key: "type", label: "種類", text: ({ type }) => organizationTypeLabels[type] },
];

export const syncSettingsFields: ContentField<SyncSettings>[] = [
  { key: "intervalMinutes", label: "間隔", text: ({ intervalMinutes }) => `${intervalMinutes}分` },
  { key: "endpoint", label: "エンドポイント", text: ({ endpoint }) => endpoint },
  { key: "bucket", label: "バケット", text: ({ bucket }) => bucket },
];

export const imageTotalFields: ContentField<ImageTotal>[] = [
  { key: "count", label: "枚数", text: ({ count }) => `${count}枚` },
  { key: "size", label: "容量", text: ({ size }) => formatSize(size) },
];

export function formatPrice(price: number) {
  return `${price.toLocaleString("ja-JP")}円`;
}

const statusField: ContentField<{ status: PublishStatus }> = {
  key: "status",
  label: "状態",
  text: ({ status }) => publishStatusLabels[status],
};

const descriptionField: ContentField<{ description: string }> = {
  key: "description",
  label: "紹介文",
  text: ({ description }) => description,
};

const imagesField: ContentField<{ imageIds: string[] }> = {
  key: "imageIds",
  label: "写真",
  className: "flex flex-wrap gap-2",
  items: ({ imageIds }) =>
    imageIds.map((id, index) => ({
      key: id,
      node: <Photo id={id} alt={`${index + 1}枚目の写真`} className="aspect-4/3 w-24" />,
    })),
};

/** 開催日のIDを、今の日付にする。 */
export function useDayName() {
  const days = useQuery(FestivalDayService.method.listFestivalDays).data?.items;
  return (id: string) => {
    if (!days) return "";
    const date = days.find((day) => day.id === id)?.content?.date;
    return date ? formatDay(date) : "削除された開催日";
  };
}

function useLocationField(): ContentField<{ locationId: string }> {
  const locations = useQuery(LocationService.method.listLocations).data?.items;
  const name = (id: string) => {
    if (!id) return "未定";
    if (!locations) return "";
    return locations.find((location) => location.id === id)?.content?.name ?? "削除された場所";
  };
  return { key: "locationId", label: "場所", text: ({ locationId }) => name(locationId) };
}

function useSessionsField(label: string): ContentField<{ sessions: Session[] }> {
  const days = useQuery(FestivalDayService.method.listFestivalDays).data?.items;
  const dayName = useDayName();
  const byDay = (a: Session, b: Session) => {
    const order = ({ festivalDayId, startsAt }: Session) =>
      `${days?.find(({ id }) => id === festivalDayId)?.content?.date} ${startsAt}`;
    return order(a).localeCompare(order(b));
  };
  return {
    key: "sessions",
    label,
    className: "tabular-nums",
    items: ({ sessions }) =>
      sessions.toSorted(byDay).map(({ festivalDayId, startsAt, endsAt }) => ({
        key: `${festivalDayId} ${startsAt} ${endsAt}`,
        node: `${dayName(festivalDayId)} ${startsAt}〜${endsAt}`,
      })),
  };
}

/** 出展の項目。場所と開催日は、IDの代わりに今の名前で見せる。 */
export function useBoothFields(): ContentField<BoothContent>[] {
  return [
    { key: "name", label: "名前", text: ({ name }) => name },
    statusField,
    descriptionField,
    useLocationField(),
    useSessionsField("営業時間"),
    imagesField,
    {
      key: "menu",
      label: "メニュー",
      className: "flex flex-col gap-1",
      items: ({ menu }) =>
        menu.map(({ name, price, description, imageId }) => ({
          key: JSON.stringify([name, price, description, imageId]),
          node: (
            <span className="flex gap-2 @max-md:flex-col">
              {imageId && <Photo id={imageId} alt={`${name}の写真`} className="size-12 shrink-0" />}
              <span className="min-w-0 wrap-anywhere">
                {name} <span className="tabular-nums">{formatPrice(price)}</span>
                {description && (
                  <span className="block text-sm text-muted-foreground">{description}</span>
                )}
              </span>
            </span>
          ),
        })),
    },
  ];
}

export function useEventFields(): ContentField<EventContent>[] {
  return [
    { key: "title", label: "企画名", text: ({ title }) => title },
    statusField,
    descriptionField,
    useLocationField(),
    useSessionsField("日程"),
    imagesField,
  ];
}

export const newsFields: ContentField<NewsContent>[] = [
  { key: "title", label: "見出し", text: ({ title }) => title },
  statusField,
  { key: "body", label: "本文", text: ({ body }) => body },
  { key: "important", label: "重要", text: ({ important }) => (important ? "はい" : "いいえ") },
  imagesField,
];

function photoField<Key extends "bannerImageId" | "personPhotoId">(
  key: Key,
  label: string,
): ContentField<Record<Key, string>> {
  return {
    key,
    label,
    className: "flex",
    items: (content) =>
      content[key]
        ? [
            {
              key: content[key],
              node: <Photo id={content[key]} alt={label} className="aspect-4/3 w-24" />,
            },
          ]
        : [],
  };
}

export const sponsorFields: ContentField<SponsorContent>[] = [
  { key: "name", label: "企業名", text: ({ name }) => name },
  statusField,
  { key: "nameEn", label: "英語の企業名", text: ({ nameEn }) => nameEn },
  { key: "url", label: "企業サイト", text: ({ url }) => url },
  { key: "business", label: "事業内容", text: ({ business }) => business },
  photoField("bannerImageId", "バナー"),
  { key: "personName", label: "話し手の名前", text: ({ personName }) => personName },
  { key: "personRole", label: "話し手の肩書き", text: ({ personRole }) => personRole },
  photoField("personPhotoId", "話し手の写真"),
  { key: "catch", label: "見出しの一言", text: (content) => content.catch },
  { key: "origin", label: "原体験", text: ({ origin }) => origin },
  { key: "businessIntro", label: "事業紹介", text: ({ businessIntro }) => businessIntro },
  { key: "belief", label: "大切にしていること", text: ({ belief }) => belief },
  { key: "toStudents", label: "学生への一言", text: ({ toStudents }) => toStudents },
];

export function useKaraokeFields(): ContentField<KaraokeContent>[] {
  const canList = !!useSession().data?.canManageOrganizations;
  const organizations = useQuery(
    OrganizationService.method.listOrganizations,
    {},
    { enabled: canList },
  ).data?.items;
  const organizationName = (id: string) => {
    if (!organizations) return "";
    const found = organizations.find(({ organization }) => organization?.id === id);
    return found?.organization?.name ?? "削除された団体";
  };
  return [
    { key: "title", label: "名前", text: ({ title }) => title },
    descriptionField,
    {
      key: "organizationId",
      label: "主催",
      text: ({ organizationId }) => organizationName(organizationId),
    },
    useLocationField(),
    { key: "date", label: "日付", text: ({ date }) => formatDay(date) },
    { key: "startsAt", label: "開始", text: ({ startsAt }) => startsAt },
    { key: "endsAt", label: "終了", text: ({ endsAt }) => endsAt },
    {
      key: "changeoverSeconds",
      label: "交代時間",
      text: ({ changeoverSeconds }) => formatDuration(changeoverSeconds),
    },
    {
      key: "entries",
      label: "進行",
      className: "flex flex-col gap-1",
      items: ({ startsAt, changeoverSeconds, entries }) => {
        const times = schedule(
          entries.map(({ durationSeconds, song }) => ({
            seconds: durationSeconds,
            isBreak: !song,
          })),
          changeoverSeconds,
        );
        return entries.map(({ durationSeconds, song }, index) => ({
          // 前の曲の長さを変えただけで後ろの全部に色が付かないように、時刻は比べない。
          key: JSON.stringify([durationSeconds, song?.title, song?.artist, song?.singers]),
          node: (
            <span className="flex gap-3 @max-md:flex-col @max-md:gap-0">
              <span className="shrink-0 tabular-nums">
                {addSeconds(startsAt, times[index]?.start ?? 0)}
              </span>
              <span className="min-w-0 wrap-anywhere">
                {song ? `${song.title}（${song.artist}）` : "休憩"}{" "}
                {formatDuration(durationSeconds)}
                {song && (
                  <span className="block text-sm text-muted-foreground">
                    {song.singers.join("、")}
                  </span>
                )}
              </span>
            </span>
          ),
        }));
      },
    },
  ];
}

export function useBusFields(): ContentField<BusContent>[] {
  const dayName = useDayName();
  const direction = (key: "outbound" | "inbound", label: string): ContentField<BusContent> => ({
    key,
    label,
    className: "flex flex-col gap-1 tabular-nums",
    items: (content) => {
      const { stops, trips } = content[key] ?? ({ stops: [], trips: [] } as Partial<BusDirection>);
      return [
        ...(stops?.length ? [{ key: JSON.stringify(stops), node: stops.join(" → ") }] : []),
        ...(trips ?? []).map(({ festivalDayId, times }) => ({
          key: JSON.stringify([festivalDayId, times]),
          node: `${dayName(festivalDayId)} ${times.join(" → ")}`,
        })),
      ];
    },
  });
  return [
    { key: "name", label: "路線名", text: ({ name }) => name },
    direction("outbound", "往路"),
    direction("inbound", "復路"),
  ];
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

import { create } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import { type KaraokeContent, KaraokeContentSchema } from "@/gen/denpafest/admin/v1/karaoke_pb";

export type EntryRow = {
  key: string;
  startsAt: string;
  endsAt: string;
  /** 休憩なら、曲名などは使わない */
  isBreak: boolean;
  title: string;
  artist: string;
  /** 「、」で区切った名前 */
  singers: string;
};

export type KaraokeForm = Omit<KaraokeContent, "$typeName" | "$unknown" | "entries"> & {
  entries: EntryRow[];
};

export function toForm(content: KaraokeContent): KaraokeForm {
  return {
    ...content,
    entries: content.entries.map(({ startsAt, endsAt, song }) => ({
      key: uuidv7(),
      startsAt,
      endsAt,
      isBreak: !song,
      title: song?.title ?? "",
      artist: song?.artist ?? "",
      singers: song?.singers.join("、") ?? "",
    })),
  };
}

export function toContent(form: KaraokeForm): KaraokeContent {
  const { title, description, organizationId, locationId, date, startsAt, endsAt, entries } = form;
  return create(KaraokeContentSchema, {
    title,
    description,
    organizationId,
    locationId,
    date,
    startsAt,
    endsAt,
    entries: sorted(entries).map(({ startsAt, endsAt, isBreak, title, artist, singers }) => ({
      startsAt,
      endsAt,
      song: isBreak ? undefined : { title, artist, singers: splitNames(singers) },
    })),
  });
}

export function splitNames(text: string) {
  return text
    .split(/[、,，]/)
    .map((name) => name.trim())
    .filter(Boolean);
}

/** サーバーと同じ順に並べる。入力の途中の並びは変えない。 */
export function sorted(rows: EntryRow[]) {
  const order = ({ startsAt, endsAt }: EntryRow) => `${startsAt} ${endsAt}`;
  return rows.toSorted((a, b) => (order(a) < order(b) ? -1 : order(a) > order(b) ? 1 : 0));
}

/** ほかの行が終わる前に始まる行の `key` */
export function overlapping(rows: EntryRow[]) {
  const keys = new Set<string>();
  let end = "";
  for (const { key, startsAt, endsAt } of sorted(rows.filter((row) => row.startsAt))) {
    if (startsAt < end) keys.add(key);
    if (endsAt > end) end = endsAt;
  }
  return keys;
}

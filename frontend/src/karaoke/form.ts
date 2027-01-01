import { create } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import { type KaraokeContent, KaraokeContentSchema } from "@/gen/denpafest/admin/v1/karaoke_pb";
import { type Duration, toDuration, toSeconds } from "./duration";

export type EntryRow = {
  key: string;
  /** 休憩なら、曲名などは使わない */
  isBreak: boolean;
  duration: Duration;
  title: string;
  artist: string;
  /** 「、」で区切った名前 */
  singers: string;
};

export type KaraokeForm = Omit<
  KaraokeContent,
  "$typeName" | "$unknown" | "changeoverSeconds" | "entries"
> & { changeover: Duration; entries: EntryRow[] };

export function toForm({ changeoverSeconds, entries, ...content }: KaraokeContent): KaraokeForm {
  return {
    ...content,
    changeover: toDuration(changeoverSeconds),
    entries: entries.map(({ durationSeconds, song }) => ({
      key: uuidv7(),
      isBreak: !song,
      duration: toDuration(durationSeconds),
      title: song?.title ?? "",
      artist: song?.artist ?? "",
      singers: song?.singers.join("、") ?? "",
    })),
  };
}

export function toContent(form: KaraokeForm): KaraokeContent {
  const { title, description, organizationId, locationId, date, startsAt, endsAt } = form;
  return create(KaraokeContentSchema, {
    title,
    description,
    organizationId,
    locationId,
    date,
    startsAt,
    endsAt,
    changeoverSeconds: toSeconds(form.changeover),
    entries: form.entries.map(({ isBreak, duration, title, artist, singers }) => ({
      durationSeconds: toSeconds(duration),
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

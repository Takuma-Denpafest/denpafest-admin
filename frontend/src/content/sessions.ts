import type { MessageInitShape } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import type { Session, SessionSchema } from "@/gen/denpafest/admin/v1/content_pb";

/** 入力の途中の時刻。追加や削除で入れ替わらない目印を付ける */
export type SessionRow = { key: string; festivalDayId: string; startsAt: string; endsAt: string };

export function toRows(sessions: Session[]): SessionRow[] {
  return sessions.map(({ festivalDayId, startsAt, endsAt }) => ({
    key: uuidv7(),
    festivalDayId,
    startsAt,
    endsAt,
  }));
}

export function fromRows(rows: SessionRow[]): MessageInitShape<typeof SessionSchema>[] {
  return rows.map(({ key: _, ...session }) => session);
}

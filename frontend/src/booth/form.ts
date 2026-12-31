import { create } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import { type BoothContent, BoothContentSchema } from "@/gen/denpafest/admin/v1/booth_pb";

/** 入力の途中の内容。行には、追加や削除で入れ替わらない目印を付ける */
export type BoothForm = Omit<BoothContent, "sessions" | "menu"> & {
  sessions: SessionRow[];
  menu: MenuRow[];
};

export type SessionRow = { key: string; festivalDayId: string; startsAt: string; endsAt: string };

/** 価格は、消して打ち直せるように文字で持つ */
export type MenuRow = {
  key: string;
  name: string;
  price: string;
  description: string;
  imageId: string;
};

export function toForm(content: BoothContent): BoothForm {
  return {
    ...content,
    sessions: content.sessions.map(({ festivalDayId, startsAt, endsAt }) => ({
      key: uuidv7(),
      festivalDayId,
      startsAt,
      endsAt,
    })),
    menu: content.menu.map(({ name, price, description, imageId }) => ({
      key: uuidv7(),
      name,
      price: String(price),
      description,
      imageId,
    })),
  };
}

export function toContent(form: BoothForm): BoothContent {
  const { organizationId, name, description, locationId, status, sessions, menu, imageIds } = form;
  return create(BoothContentSchema, {
    organizationId,
    name,
    description,
    locationId,
    status,
    imageIds,
    sessions: sessions.map(({ key: _, ...session }) => session),
    menu: menu.map(({ key: _, price, ...item }) => ({ ...item, price: Number(price) })),
  });
}

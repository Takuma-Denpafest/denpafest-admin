import { create } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import {
  type BusContent,
  BusContentSchema,
  type BusDirection,
} from "@/gen/denpafest/admin/v1/bus_pb";

/** 停留所を足したり並べ替えたりしても、時刻がずれないように、時刻は停留所の `key` で引く。 */
export type DirectionForm = { stops: StopRow[]; trips: TripRow[] };
export type StopRow = { key: string; name: string };
export type TripRow = { key: string; festivalDayId: string; times: Record<string, string> };

export type BusForm = { name: string; outbound: DirectionForm; inbound: DirectionForm };

export function toForm({ name, outbound, inbound }: BusContent): BusForm {
  return { name, outbound: direction(outbound), inbound: direction(inbound) };
}

function direction(content?: BusDirection): DirectionForm {
  const stops = (content?.stops ?? []).map((name) => ({ key: uuidv7(), name }));
  const trips = (content?.trips ?? []).map(({ festivalDayId, times }) => ({
    key: uuidv7(),
    festivalDayId,
    times: Object.fromEntries(stops.map(({ key }, index) => [key, times[index] ?? ""])),
  }));
  return { stops, trips };
}

export function toContent({ name, outbound, inbound }: BusForm): BusContent {
  const content = ({ stops, trips }: DirectionForm) => ({
    stops: stops.map(({ name }) => name),
    trips: trips.map(({ festivalDayId, times }) => ({
      festivalDayId,
      times: stops.map(({ key }) => times[key] ?? ""),
    })),
  });
  return create(BusContentSchema, {
    name,
    outbound: content(outbound),
    inbound: content(inbound),
  });
}

import { useQuery } from "@connectrpc/connect-query";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { FormSection } from "@/components/FormSection";
import { MoveButtons } from "@/components/MoveButtons";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { formatDay } from "@/content/dates";
import { FestivalDayService } from "@/gen/denpafest/admin/v1/festival_day_pb";
import type { DirectionForm } from "./form";

type Props = {
  name: "outbound" | "inbound";
  /** 「往路」か「復路」 */
  label: string;
  value: DirectionForm;
  onChange: (change: Partial<DirectionForm>) => void;
  error?: ApiError;
};

/** 片方の向きの、停留所と便 */
export function DirectionFields(props: Props) {
  const errorOf = (field: string) =>
    props.error?.field === `${props.name}.${field}` ? props.error.message : undefined;
  return (
    <FormSection title={props.label}>
      <Stops {...props} errorOf={errorOf} />
      <Trips {...props} errorOf={errorOf} />
    </FormSection>
  );
}

type PartProps = Props & { errorOf: (field: string) => string | undefined };

function Stops({ label, value: { stops }, onChange, errorOf }: PartProps) {
  return (
    <>
      <h3 className="font-medium">停留所</h3>
      <RowList>
        {stops.map((stop, index) => {
          const title = `${index + 1}番目の停留所`;
          return (
            <Row
              key={stop.key}
              title={`${index + 1}番目`}
              moves={
                <MoveButtons
                  name={`${label}の${title}`}
                  index={index}
                  count={stops.length}
                  onMove={(to) =>
                    onChange({
                      stops: stops.filter((other) => other !== stop).toSpliced(to, 0, stop),
                    })
                  }
                />
              }
              remove={
                <RowDelete
                  label={`${label}の${title}を削除`}
                  onClick={() => onChange({ stops: stops.filter((other) => other !== stop) })}
                />
              }
            >
              <div className="min-w-0 flex-1 @2xl:w-80 @2xl:flex-none">
                <TextField
                  id={`stop-${stop.key}`}
                  label={title}
                  required
                  maxLength={100}
                  autoComplete="off"
                  value={stop.name}
                  onChange={(name) =>
                    onChange({
                      stops: stops.map((other) => (other === stop ? { ...stop, name } : other)),
                    })
                  }
                  error={errorOf(`stops.${index}`)}
                />
              </div>
            </Row>
          );
        })}
      </RowList>
      {errorOf("stops") && <FieldError>停留所を2つ以上入れてください。</FieldError>}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        onClick={() => onChange({ stops: [...stops, { key: uuidv7(), name: "" }] })}
      >
        停留所を追加
      </Button>
    </>
  );
}

function Trips({ name, label, error, value: { stops, trips }, onChange, errorOf }: PartProps) {
  const [added, setAdded] = useState("");
  const list = useQuery(FestivalDayService.method.listFestivalDays);
  const days = (list.data?.items ?? []).flatMap(({ id, content }) =>
    content ? [{ value: id, label: formatDay(content.date) }] : [],
  );
  const firstDay = days[0]?.value;
  return (
    <>
      <h3 className="mt-2 font-medium">便</h3>
      {trips.length > 0 && (
        // 停留所が多いと、広い幅でも1行に収まらない。
        <div className="-m-1 overflow-x-auto p-1">
          <RowList>
            {trips.map((trip, index) => {
              const update = (change: Partial<typeof trip>) =>
                onChange({
                  trips: trips.map((other) => (other === trip ? { ...trip, ...change } : other)),
                });
              return (
                <Row
                  key={trip.key}
                  nowrap
                  title={`${index + 1}便目`}
                  added={trip.key === added}
                  invalid={error?.field?.startsWith(`${name}.trips.${index}.`)}
                  summary={{
                    main: days.find(({ value }) => value === trip.festivalDayId)?.label,
                    tail: [stops.at(0), stops.at(-1)]
                      .map((stop) => stop && trip.times[stop.key])
                      .filter(Boolean)
                      .join("〜"),
                  }}
                  remove={
                    <RowDelete
                      label={`${label}の${index + 1}便目を削除`}
                      onClick={() => onChange({ trips: trips.filter((other) => other !== trip) })}
                    />
                  }
                >
                  <div className="w-full shrink-0 @2xl:w-36">
                    <SelectField
                      id={`day-${trip.key}`}
                      label="開催日"
                      value={trip.festivalDayId}
                      onChange={(festivalDayId) => update({ festivalDayId })}
                      error={errorOf(`trips.${index}.festival_day_id`)}
                      options={days}
                    />
                  </div>
                  {stops.map(({ key, name }, stop) => (
                    <div key={key} className="w-full shrink-0 @2xl:w-28">
                      <TextField
                        id={`time-${trip.key}-${key}`}
                        label={name || `${stop + 1}番目`}
                        type="time"
                        required
                        value={trip.times[key] ?? ""}
                        onChange={(time) => update({ times: { ...trip.times, [key]: time } })}
                        error={errorOf(`trips.${index}.times.${stop}`)}
                      />
                    </div>
                  ))}
                </Row>
              );
            })}
          </RowList>
        </div>
      )}
      {list.data && !firstDay ? (
        <p className="text-muted-foreground">
          開催日がまだ決まっていないため、便は入力できません。
        </p>
      ) : (
        <Button
          type="button"
          variant="outline"
          className="self-start"
          disabled={!firstDay || stops.length === 0}
          onClick={() => {
            const key = uuidv7();
            setAdded(key);
            onChange({
              trips: [
                ...trips,
                {
                  key,
                  festivalDayId: trips.at(-1)?.festivalDayId ?? firstDay ?? "",
                  times: {},
                },
              ],
            });
          }}
        >
          便を追加
        </Button>
      )}
    </>
  );
}

import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { useSession } from "@/auth/session";
import { FormDialog } from "@/components/FormDialog";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { TextField } from "@/components/TextField";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDay } from "@/content/dates";
import { TimetablePanel } from "@/day/TimetablePanel";
import {
  FestivalDayService,
  type ListFestivalDaysResponse_Item,
} from "@/gen/denpafest/admin/v1/festival_day_pb";

export const Route = createFileRoute("/$year/days/")({ component: DayList });

function DayList() {
  const canEdit = useSession().data?.canEditFestival;
  const list = useQuery(FestivalDayService.method.listFestivalDays);
  const items = list.data?.items ?? [];
  return (
    <>
      <PageHeader title="開催日">{canEdit && <AddDay />}</PageHeader>
      <QueryStatus query={list} />
      {list.data && items.length === 0 && (
        <p>開催日はまだありません。追加すると、出展の営業時間を入力できます。</p>
      )}
      {items.length > 0 && (
        <>
          <Panel>
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>日付</TableHead>
                  <TableHead className="@max-sm:hidden">開場時間</TableHead>
                  <TableHead className="w-full">タイムテーブル</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {items.map((item) => (
                  <DayRow key={item.id} item={item} />
                ))}
              </TableBody>
            </Table>
          </Panel>
          <section className="flex flex-col gap-4">
            <h2 className="text-lg font-semibold">タイムテーブル</h2>
            <div className="grid items-start gap-4 lg:grid-cols-2">
              {items.map(
                ({ id, content }) =>
                  content && (
                    <TimetablePanel key={id} id={id} content={content} canEdit={canEdit} />
                  ),
              )}
            </div>
          </section>
        </>
      )}
    </>
  );
}

function DayRow({ item: { id, content } }: { item: ListFestivalDaysResponse_Item }) {
  if (!content) return null;
  const timetable = content.timetable.length > 0 ? `${content.timetable.length}件` : "未入力";
  return (
    <TableRow className="relative">
      <TableCell>
        <Link
          from={Route.fullPath}
          to="/$year/days/$id"
          params={(prev) => ({ ...prev, id })}
          className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
        >
          {formatDay(content.date)}
        </Link>
      </TableCell>
      <TableCell className="tabular-nums @max-sm:hidden">
        {content.opensAt}〜{content.closesAt}
      </TableCell>
      <TableCell>
        <Link
          from={Route.fullPath}
          to="/$year/days/$id"
          params={(prev) => ({ ...prev, id })}
          search={{ tab: "timetable" }}
          aria-label={`${formatDay(content.date)}のタイムテーブル、${timetable}`}
          className={cn(
            "relative z-1 underline decoration-border underline-offset-4",
            content.timetable.length === 0 && "text-warning",
          )}
        >
          {timetable}
        </Link>
      </TableCell>
    </TableRow>
  );
}

function AddDay() {
  const { year } = Route.useParams();
  const [id, setId] = useState("");
  const [date, setDate] = useState("");
  const [opensAt, setOpensAt] = useState("");
  const [closesAt, setClosesAt] = useState("");
  const client = useQueryClient();
  const create = useMutation(FestivalDayService.method.createFestivalDay, {
    onSuccess: () => client.invalidateQueries(),
  });
  return (
    <FormDialog
      trigger="開催日を追加"
      title="開催日を追加"
      action="追加"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても2つできないように、IDは開いたときに決める。
        setId(uuidv7());
        setDate("");
        create.reset();
      }}
      onSubmit={() => create.mutateAsync({ id, content: { date, opensAt, closesAt } })}
    >
      {(errorOf) => (
        <>
          <TextField
            id="date"
            label="日付"
            type="date"
            required
            min={`${year}-01-01`}
            max={`${year}-12-31`}
            value={date}
            onChange={setDate}
            error={errorOf("date")}
          />
          <TextField
            id="opens-at"
            label="開場"
            type="time"
            required
            value={opensAt}
            onChange={setOpensAt}
            error={errorOf("opens_at")}
          />
          <TextField
            id="closes-at"
            label="閉場"
            type="time"
            required
            value={closesAt}
            onChange={setClosesAt}
            error={errorOf("closes_at")}
          />
        </>
      )}
    </FormDialog>
  );
}

import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { useSession } from "@/auth/session";
import { ConfirmButton } from "@/components/ConfirmButton";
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
        <Panel>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>日付</TableHead>
                <TableHead className="w-full">開場時間</TableHead>
                {canEdit && (
                  <TableHead>
                    <span className="sr-only">操作</span>
                  </TableHead>
                )}
              </TableRow>
            </TableHeader>
            <TableBody>
              {items.map((item) => (
                <DayRow key={item.id} item={item} canEdit={canEdit} />
              ))}
            </TableBody>
          </Table>
        </Panel>
      )}
    </>
  );
}

function DayRow({ item, canEdit }: { item: ListFestivalDaysResponse_Item; canEdit?: boolean }) {
  const client = useQueryClient();
  const remove = useMutation(FestivalDayService.method.deleteFestivalDay, {
    onSettled: () => client.invalidateQueries(),
  });
  const { id, version, content } = item;
  if (!content) return null;
  const day = formatDay(content.date);
  return (
    <TableRow>
      <TableCell className="whitespace-nowrap">{day}</TableCell>
      <TableCell className="tabular-nums">
        {content.opensAt}〜{content.closesAt}
      </TableCell>
      {canEdit && (
        <TableCell>
          <ConfirmButton
            variant="ghost"
            label={`${day}を削除`}
            title={`${day}を開催日から削除しますか？`}
            description="監査ログから元に戻せます。"
            action="削除"
            onConfirm={() => remove.mutateAsync({ id, version })}
          >
            削除
          </ConfirmButton>
        </TableCell>
      )}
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

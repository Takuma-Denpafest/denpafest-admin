import { Link } from "@tanstack/react-router";
import { cn } from "cn";
import { ColorChip } from "@/components/ColorChip";
import { Panel } from "@/components/Panel";
import { buttonVariants } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDay } from "@/content/dates";
import type { FestivalDayContent } from "@/gen/denpafest/admin/v1/festival_day_pb";

type Props = { id: string; content: FestivalDayContent; canEdit?: boolean };

/** 1日のタイムテーブル */
export function TimetablePanel({ id, content: { date, timetable }, canEdit }: Props) {
  return (
    <Panel>
      <div className="flex min-h-14 items-center justify-between gap-3 border-b px-4 py-2">
        <h3 className="font-medium">{formatDay(date)}</h3>
        {canEdit && (
          <Link
            from="/$year"
            to="/$year/days/$id"
            params={(prev) => ({ ...prev, id })}
            search={{ tab: "timetable" }}
            aria-label={`${formatDay(date)}のタイムテーブルを編集`}
            className={cn(buttonVariants({ variant: "outline", size: "sm" }))}
          >
            編集
          </Link>
        )}
      </div>
      {timetable.length === 0 ? (
        <p className="p-4 text-muted-foreground">未入力</p>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>時刻</TableHead>
              <TableHead className="w-full">内容</TableHead>
              <TableHead>色</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {timetable.map(({ startsAt, label, color }, index) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: 同じ内容の行もあり、行は状態を持たない
              <TableRow key={index}>
                <TableCell className="tabular-nums">{startsAt}</TableCell>
                <TableCell className="whitespace-normal wrap-anywhere">{label}</TableCell>
                <TableCell>
                  <ColorChip color={color} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </Panel>
  );
}

import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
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
import { festivalStatusLabels } from "@/festival/labels";

export const Route = createFileRoute("/$year/festivals/")({ component: FestivalList });

function FestivalList() {
  const session = useSession().data;
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <PageTitle>年度</PageTitle>
        </div>
        {session?.canCreateFestival && (
          <Link from={Route.fullPath} to="/$year/festivals/new" className={cn(buttonVariants())}>
            年度を作成
          </Link>
        )}
      </div>
      <Panel>
        <Table className="table-fixed">
          <TableHeader>
            <TableRow>
              <TableHead className="w-24">開催年</TableHead>
              <TableHead>名称</TableHead>
              <TableHead className="w-28">状態</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {session?.festivals.map(({ year, name, status }) => (
              <TableRow key={year} className="relative">
                <TableCell>{year}</TableCell>
                <TableCell className="truncate" title={name}>
                  <Link
                    to="/$year"
                    params={{ year: String(year) }}
                    className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                  >
                    {name}
                  </Link>
                </TableCell>
                <TableCell>{festivalStatusLabels[status]}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Panel>
    </>
  );
}

import { createFileRoute, Link } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { festivalStatusLabels } from "@/festival/labels";
import { NewFestival } from "@/festival/NewFestival";
import { PublishFestival } from "@/festival/PublishFestival";
import { FestivalStatus } from "@/gen/denpafest/admin/v1/festival_pb";

export const Route = createFileRoute("/$year/festivals/")({ component: FestivalList });

function FestivalList() {
  const session = useSession().data;
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <PageTitle>年度</PageTitle>
        </div>
        {session?.canCreateFestival && <NewFestival />}
      </div>
      <Panel>
        <Table className="table-fixed">
          <TableHeader>
            <TableRow>
              <TableHead className="w-20 @md:w-24">開催年</TableHead>
              <TableHead>名称</TableHead>
              <TableHead className="w-28 @max-md:hidden">状態</TableHead>
              {session?.canCreateFestival && (
                <TableHead className="w-28 @md:w-32">
                  <span className="sr-only">操作</span>
                </TableHead>
              )}
            </TableRow>
          </TableHeader>
          <TableBody>
            {session?.festivals.map((festival) => {
              const { year, name, status } = festival;
              return (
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
                    <p className="text-muted-foreground @md:hidden">
                      {festivalStatusLabels[status]}
                    </p>
                  </TableCell>
                  <TableCell className="@max-md:hidden">{festivalStatusLabels[status]}</TableCell>
                  {session.canCreateFestival && (
                    <TableCell className="text-right">
                      {status === FestivalStatus.PREPARING && (
                        <PublishFestival festival={festival} festivals={session.festivals} />
                      )}
                    </TableCell>
                  )}
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      </Panel>
    </>
  );
}

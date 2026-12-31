import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { type SubmitEvent, useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { describeError } from "@/api/errors";
import { useSession } from "@/auth/session";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { FieldGroup } from "@/components/ui/field";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { FestivalService } from "@/gen/denpafest/admin/v1/festival_pb";

export const Route = createFileRoute("/$year/festivals/new")({ component: NewFestival });

function NewFestival() {
  // 押し直しても2つできないように、IDは画面を開いたときに決める。
  const [id] = useState(() => uuidv7());
  const latest = useSession().data?.festivals[0];
  // 最も新しい年度の次を、初めの値にする。
  const [year, setYear] = useState(() => (latest ? String(latest.year + 1) : ""));
  const [edition, setEdition] = useState(() => (latest ? String(latest.edition + 1) : ""));
  const [name, setName] = useState("");
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(FestivalService.method.createFestival, {
    onSuccess: async () => {
      await client.invalidateQueries();
      await navigate({ to: "/$year/organizations", params: { year }, ignoreBlocker: true });
    },
  });
  useUnsavedWarning(name !== "");

  const error = create.error ? describeError(create.error) : undefined;
  const errorOf = (field: string) => (error?.field === field ? error.message : undefined);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (create.isPending) return;
    create.mutate({ id, year: Number(year), edition: Number(edition), name });
  }

  return (
    <>
      <PageTitle>年度を作成</PageTitle>
      <form onSubmit={submit} className="max-w-md">
        <FieldGroup>
          <TextField
            id="year"
            label="開催年"
            type="number"
            min={2000}
            max={2100}
            required
            value={year}
            onChange={setYear}
            error={errorOf("year")}
          />
          <TextField
            id="edition"
            label="第何回"
            type="number"
            min={1}
            max={999}
            required
            value={edition}
            onChange={setEdition}
            error={errorOf("edition")}
          />
          <TextField
            id="name"
            label="名称"
            required
            maxLength={100}
            autoFocus
            autoComplete="off"
            value={name}
            onChange={setName}
            error={errorOf("name")}
          />
          <p className="text-sm text-muted-foreground">
            準備中として作ります。実行委員のパスワードは、新しい年度でも同じものを使います。
          </p>
          {error && !error.field && !error.notLoggedIn && <ErrorAlert error={create.error} />}
          <Button type="submit" disabled={create.isPending} className="self-start">
            年度を作成
          </Button>
        </FieldGroup>
      </form>
    </>
  );
}

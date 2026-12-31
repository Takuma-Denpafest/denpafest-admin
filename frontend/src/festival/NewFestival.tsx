import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { useSession } from "@/auth/session";
import { FormDialog } from "@/components/FormDialog";
import { TextField } from "@/components/TextField";
import { FestivalService } from "@/gen/denpafest/admin/v1/festival_pb";

export function NewFestival() {
  const latest = useSession().data?.festivals[0];
  const [id, setId] = useState("");
  const [year, setYear] = useState("");
  const [edition, setEdition] = useState("");
  const [name, setName] = useState("");
  const navigate = useNavigate();
  const client = useQueryClient();
  const create = useMutation(FestivalService.method.createFestival);
  return (
    <FormDialog
      trigger="年度を作成"
      title="年度を作成"
      action="作成"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても2つできないように、IDは開いたときに決める。
        setId(uuidv7());
        // 最も新しい年度の次を、初めの値にする。
        setYear(latest ? String(latest.year + 1) : "");
        setEdition(latest ? String(latest.edition + 1) : "");
        setName("");
        create.reset();
      }}
      onSubmit={async () => {
        await create.mutateAsync({ id, year: Number(year), edition: Number(edition), name });
        await client.invalidateQueries();
        await navigate({ to: "/$year/organizations", params: { year } });
      }}
    >
      {(errorOf) => (
        <>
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
            autoComplete="off"
            value={name}
            onChange={setName}
            error={errorOf("name")}
          />
          <p className="text-sm text-muted-foreground">
            準備中として作ります。実行委員のパスワードは、新しい年度でも同じものを使います。
          </p>
        </>
      )}
    </FormDialog>
  );
}

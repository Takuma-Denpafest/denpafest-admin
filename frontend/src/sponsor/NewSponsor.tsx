import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { getRouteApi } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { FormDialog } from "@/components/FormDialog";
import { TextField } from "@/components/TextField";
import { SponsorService } from "@/gen/denpafest/admin/v1/sponsor_pb";

const route = getRouteApi("/$year");

/** 企業名だけの下書きを作り、続きを入力する画面へ移る。 */
export function NewSponsor() {
  const [id, setId] = useState("");
  const [name, setName] = useState("");
  const navigate = route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(SponsorService.method.createSponsor);
  return (
    <FormDialog
      trigger="協賛企業を追加"
      title="協賛企業を追加"
      action="下書きを作成"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても2つできないように、IDは開いたときに決める。
        setId(uuidv7());
        setName("");
        create.reset();
      }}
      onSubmit={async () => {
        await create.mutateAsync({ id, name });
        await client.invalidateQueries();
        await navigate({ to: "/$year/sponsors/$id", params: (prev) => ({ ...prev, id }) });
      }}
    >
      {(errorOf) => (
        <TextField
          id="name"
          label="企業名"
          required
          maxLength={100}
          autoComplete="off"
          value={name}
          onChange={setName}
          error={errorOf("name")}
        />
      )}
    </FormDialog>
  );
}

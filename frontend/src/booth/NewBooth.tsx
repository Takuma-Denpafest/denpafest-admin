import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { getRouteApi } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { useSession } from "@/auth/session";
import { ErrorAlert } from "@/components/ErrorAlert";
import { FormDialog } from "@/components/FormDialog";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { BoothService } from "@/gen/denpafest/admin/v1/booth_pb";
import { OrganizationService, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

const route = getRouteApi("/$year");

type Props = {
  /** 出展を持つ団体。決まっていなければ、出展がまだない団体から選ぶ。 */
  organizationId?: string;
};

/** 名前だけの下書きを作り、続きを入力する画面へ移る。 */
export function NewBooth({ organizationId }: Props) {
  const isAdmin = useSession().data?.canManageOrganizations;
  const [id, setId] = useState("");
  const [name, setName] = useState("");
  const [selected, setSelected] = useState("");
  const organizations = useQuery(
    OrganizationService.method.listOrganizations,
    {},
    { enabled: !organizationId },
  );
  const candidates = (organizations.data?.items ?? []).flatMap(({ organization, booth }) =>
    organization && !booth && organization.type !== OrganizationType.NO_BOOTH
      ? [{ value: organization.id, label: organization.name }]
      : [],
  );
  const navigate = route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(BoothService.method.createBooth);
  return (
    <FormDialog
      trigger="出展を追加"
      title="出展を追加"
      action="下書きを作成"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても失敗しないように、IDは開いたときに決める。
        setId(uuidv7());
        setName("");
        setSelected("");
        create.reset();
      }}
      onSubmit={async () => {
        await create.mutateAsync({ id, organizationId: organizationId ?? selected, name });
        await client.invalidateQueries();
        if (isAdmin) {
          await navigate({ to: "/$year/booths/$id", params: (prev) => ({ ...prev, id }) });
        }
      }}
    >
      {(errorOf) => (
        <>
          {organizations.isError && (
            <ErrorAlert error={organizations.error} onRetry={() => organizations.refetch()} />
          )}
          {!organizationId && (
            <SelectField
              id="organization"
              label="団体"
              required
              value={selected}
              onChange={setSelected}
              error={
                organizations.data && candidates.length === 0
                  ? "出展がまだない団体はありません。先に団体を登録してください。"
                  : errorOf("organization_id")
              }
              options={[{ value: "", label: "選んでください" }, ...candidates]}
            />
          )}
          <TextField
            id="name"
            label="出展の名前"
            required
            maxLength={100}
            autoComplete="off"
            value={name}
            onChange={setName}
            error={errorOf("name")}
          />
        </>
      )}
    </FormDialog>
  );
}

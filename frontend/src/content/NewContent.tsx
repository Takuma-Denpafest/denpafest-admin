import { useQuery } from "@connectrpc/connect-query";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { ErrorAlert } from "@/components/ErrorAlert";
import { FormDialog } from "@/components/FormDialog";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import {
  type ListOrganizationsResponse_Item,
  OrganizationService,
} from "@/gen/denpafest/admin/v1/organization_pb";

export type NewDraft = { id: string; organizationId: string; name: string };

type Props = {
  /** 「出展を追加」など */
  title: string;
  /** 名前の入力欄の見出しと、APIでの項目名 */
  nameLabel: string;
  nameField: string;
  /** 持ち主の団体。決まっていなければ選んでもらう。 */
  organizationId?: string;
  /** 初めに選んでおく団体 */
  defaultOrganizationId?: string;
  canOwn?: (item: ListOrganizationsResponse_Item) => boolean;
  /** 選べる団体がないときの説明 */
  noCandidates?: string;
  onCreate: (draft: NewDraft) => Promise<unknown>;
  onCreated: (id: string) => Promise<unknown>;
};

/** 名前だけの下書きを作り、続きを入力する画面へ移る。 */
export function NewContent(props: Props) {
  const { title, nameLabel, nameField, organizationId, defaultOrganizationId = "" } = props;
  const [id, setId] = useState("");
  const [name, setName] = useState("");
  const [selected, setSelected] = useState("");
  const organizations = useQuery(
    OrganizationService.method.listOrganizations,
    {},
    { enabled: !organizationId },
  );
  const candidates = (organizations.data?.items ?? [])
    .filter((item) => props.canOwn?.(item) ?? true)
    .flatMap(({ organization }) =>
      organization ? [{ value: organization.id, label: organization.name }] : [],
    );
  const client = useQueryClient();
  const create = useMutation({ mutationFn: props.onCreate });
  return (
    <FormDialog
      trigger={title}
      title={title}
      action="下書きを作成"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても失敗しないように、IDは開いたときに決める。
        setId(uuidv7());
        setName("");
        setSelected(defaultOrganizationId);
        create.reset();
      }}
      onSubmit={async () => {
        await create.mutateAsync({ id, organizationId: organizationId ?? selected, name });
        await client.invalidateQueries();
        await props.onCreated(id);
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
                  ? props.noCandidates
                  : errorOf("organization_id")
              }
              options={[{ value: "", label: "選んでください" }, ...candidates]}
            />
          )}
          <TextField
            id="name"
            label={nameLabel}
            required
            maxLength={100}
            autoComplete="off"
            value={name}
            onChange={setName}
            error={errorOf(nameField)}
          />
        </>
      )}
    </FormDialog>
  );
}

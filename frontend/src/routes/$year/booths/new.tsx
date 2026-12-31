import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { type SubmitEvent, useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { describeError } from "@/api/errors";
import { useSession } from "@/auth/session";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { FieldGroup } from "@/components/ui/field";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { BoothService } from "@/gen/denpafest/admin/v1/booth_pb";
import { OrganizationService, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

export const Route = createFileRoute("/$year/booths/new")({ component: NewBooth });

function NewBooth() {
  // 押し直しても2つできないように、IDは画面を開いたときに決める。
  const [id] = useState(() => uuidv7());
  const session = useSession().data;
  const isAdmin = session?.canManageOrganizations;
  const [name, setName] = useState("");
  const [selected, setSelected] = useState("");
  const organizationId = isAdmin ? selected : (session?.organization?.id ?? "");
  const organizations = useQuery(
    OrganizationService.method.listOrganizations,
    {},
    { enabled: isAdmin },
  );
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(BoothService.method.createBooth, {
    onSuccess: async () => {
      await client.invalidateQueries();
      await navigate({
        to: "/$year/booths/$id",
        params: (prev) => ({ ...prev, id }),
        replace: true,
        ignoreBlocker: true,
      });
    },
  });
  useUnsavedWarning(name !== "" || selected !== "");

  const error = create.error ? describeError(create.error) : undefined;

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!create.isPending) create.mutate({ id, organizationId, name });
  }

  return (
    <>
      <PageTitle>出展を追加</PageTitle>
      <form onSubmit={submit} className="max-w-md">
        <FieldGroup>
          {organizations.isError && (
            <ErrorAlert error={organizations.error} onRetry={() => organizations.refetch()} />
          )}
          {isAdmin && (
            <SelectField
              id="organization"
              label="団体"
              required
              value={selected}
              onChange={setSelected}
              error={error?.field === "organization_id" ? error.message : undefined}
              options={[
                { value: "", label: "選んでください" },
                ...(organizations.data?.items ?? []).flatMap(({ organization }) =>
                  organization && organization.type !== OrganizationType.NO_BOOTH
                    ? [{ value: organization.id, label: organization.name }]
                    : [],
                ),
              ]}
            />
          )}
          <TextField
            id="name"
            label="出展の名前"
            required
            maxLength={100}
            autoFocus={!isAdmin}
            autoComplete="off"
            value={name}
            onChange={setName}
            error={error?.field === "name" ? error.message : undefined}
          />
          {error && !error.field && !error.notLoggedIn && <ErrorAlert error={create.error} />}
          <Button type="submit" disabled={create.isPending} className="self-start">
            下書きを作成
          </Button>
        </FieldGroup>
      </form>
    </>
  );
}

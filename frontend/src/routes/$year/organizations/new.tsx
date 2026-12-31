import { createConnectQueryKey, useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { type SubmitEvent, useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { describeError } from "@/api/errors";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { OrganizationService, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";
import { organizationTypeLabels } from "@/organization/labels";

export const Route = createFileRoute("/$year/organizations/new")({ component: NewOrganization });

const types = [
  OrganizationType.COMMERCIAL,
  OrganizationType.NON_COMMERCIAL,
  OrganizationType.NO_BOOTH,
];

function NewOrganization() {
  // 押し直しても同じ団体が2つできないように、IDは画面を開いたときに決める。
  const [id] = useState(() => uuidv7());
  const [name, setName] = useState("");
  const [type, setType] = useState<OrganizationType>();
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(OrganizationService.method.createOrganization, {
    onSuccess: async () => {
      await client.invalidateQueries({
        queryKey: createConnectQueryKey({
          schema: OrganizationService,
          cardinality: undefined,
        }),
      });
      await navigate({
        to: "/$year/organizations/$id",
        params: (prev) => ({ ...prev, id }),
        ignoreBlocker: true,
      });
    },
  });
  useUnsavedWarning(name !== "" || type !== undefined);

  const error = create.error ? describeError(create.error) : undefined;
  const typeError = error?.field === "type" ? error.message : undefined;

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!create.isPending) create.mutate({ id, name, type });
  }

  return (
    <>
      <PageTitle>団体を登録</PageTitle>
      <form onSubmit={submit} className="max-w-md">
        <FieldGroup>
          <TextField
            id="name"
            label="団体名"
            required
            maxLength={100}
            autoFocus
            autoComplete="off"
            value={name}
            onChange={setName}
            error={error?.field === "name" ? error.message : undefined}
          />
          <FieldSet>
            <FieldLegend variant="label">種類</FieldLegend>
            <RadioGroup
              required
              value={type ?? null}
              onValueChange={(value) => setType(value as OrganizationType)}
            >
              {types.map((value) => (
                <Field key={value} orientation="horizontal">
                  <RadioGroupItem id={`type-${value}`} value={value} />
                  <FieldLabel htmlFor={`type-${value}`} className="font-normal">
                    {organizationTypeLabels[value]}
                  </FieldLabel>
                </Field>
              ))}
            </RadioGroup>
            {typeError && <FieldError>{typeError}</FieldError>}
          </FieldSet>
          {error && !error.field && !error.notLoggedIn && <ErrorAlert error={create.error} />}
          <Button type="submit" disabled={create.isPending} className="self-start">
            団体を登録
          </Button>
        </FieldGroup>
      </form>
    </>
  );
}

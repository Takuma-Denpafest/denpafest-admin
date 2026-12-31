import { createConnectQueryKey, useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, useBlocker } from "@tanstack/react-router";
import { type SubmitEvent, useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { describeError } from "@/api/errors";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { OrganizationService, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";
import { organizationTypeLabels } from "@/organization/labels";

export const Route = createFileRoute("/_app/organizations/new")({ component: NewOrganization });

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
      await navigate({ to: "/organizations/$id", params: { id }, ignoreBlocker: true });
    },
  });
  const dirty = name !== "" || type !== undefined;
  useBlocker({
    shouldBlockFn: () => dirty && !confirm("入力した内容は保存されていません。移動しますか？"),
    enableBeforeUnload: dirty,
  });

  const error = create.error ? describeError(create.error) : undefined;
  const nameError = error?.field === "name" ? error.message : undefined;
  const typeError = error?.field === "type" ? error.message : undefined;

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!create.isPending) create.mutate({ id, name, type });
  }

  return (
    <>
      <h1 className="text-2xl font-semibold">団体を登録</h1>
      <form onSubmit={submit} className="max-w-md">
        <FieldGroup>
          <Field data-invalid={!!nameError}>
            <FieldLabel htmlFor="name">団体名</FieldLabel>
            <Input
              id="name"
              required
              maxLength={100}
              autoFocus
              autoComplete="off"
              value={name}
              onChange={(event) => setName(event.target.value)}
              aria-invalid={!!nameError}
              aria-describedby={nameError ? "name-error" : undefined}
            />
            {nameError && <FieldError id="name-error">{nameError}</FieldError>}
          </Field>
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

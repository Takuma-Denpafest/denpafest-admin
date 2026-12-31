import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { getRouteApi } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { FormDialog } from "@/components/FormDialog";
import { TextField } from "@/components/TextField";
import { Field, FieldError, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import {
  OrganizationService,
  type OrganizationType,
} from "@/gen/denpafest/admin/v1/organization_pb";
import { organizationTypeLabels, organizationTypes } from "@/organization/labels";

const route = getRouteApi("/$year");

/** 登録すると、伝えるパスワードを出した団体の画面へ移る。 */
export function NewOrganization() {
  const [id, setId] = useState("");
  const [name, setName] = useState("");
  const [type, setType] = useState<OrganizationType>();
  const navigate = route.useNavigate();
  const client = useQueryClient();
  const create = useMutation(OrganizationService.method.createOrganization);
  return (
    <FormDialog
      trigger="団体を登録"
      title="団体を登録"
      action="登録"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても2つできないように、IDは開いたときに決める。
        setId(uuidv7());
        setName("");
        setType(undefined);
        create.reset();
      }}
      onSubmit={async () => {
        await create.mutateAsync({ id, name, type });
        await client.invalidateQueries();
        await navigate({
          to: "/$year/organizations/$id",
          params: (prev) => ({ ...prev, id }),
          search: { registered: true },
        });
      }}
    >
      {(errorOf) => (
        <>
          <TextField
            id="name"
            label="団体名"
            required
            maxLength={100}
            autoComplete="off"
            value={name}
            onChange={setName}
            error={errorOf("name")}
          />
          <FieldSet>
            <FieldLegend variant="label">種類</FieldLegend>
            <RadioGroup
              required
              value={type ?? null}
              onValueChange={(value) => setType(value as OrganizationType)}
            >
              {organizationTypes.map((value) => (
                <Field key={value} orientation="horizontal">
                  <RadioGroupItem id={`type-${value}`} value={value} />
                  <FieldLabel htmlFor={`type-${value}`} className="font-normal">
                    {organizationTypeLabels[value]}
                  </FieldLabel>
                </Field>
              ))}
            </RadioGroup>
            {errorOf("type") && <FieldError>{errorOf("type")}</FieldError>}
          </FieldSet>
        </>
      )}
    </FormDialog>
  );
}

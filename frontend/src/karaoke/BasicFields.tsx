import { useQuery } from "@connectrpc/connect-query";
import { getRouteApi } from "@tanstack/react-router";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";
import { DurationField } from "./DurationField";

const route = getRouteApi("/$year");

/** 作るときに必ず要る項目 */
export type Basics = {
  title: string;
  organizationId: string;
  date: string;
  startsAt: string;
  endsAt: string;
  changeover: string;
};

type Props = {
  value: Basics;
  onChange: (change: Partial<Basics>) => void;
  errorOf: (field: string) => string | undefined;
};

export function BasicFields({ value, onChange, errorOf }: Props) {
  const { year } = route.useParams();
  const organizations = useQuery(OrganizationService.method.listOrganizations).data?.items ?? [];
  return (
    <>
      <TextField
        id="title"
        label="名前"
        required
        maxLength={100}
        autoComplete="off"
        value={value.title}
        onChange={(title) => onChange({ title })}
        error={errorOf("title")}
      />
      <div className="max-w-xs">
        <SelectField
          id="organization"
          label="主催"
          required
          value={value.organizationId}
          onChange={(organizationId) => onChange({ organizationId })}
          error={errorOf("organization_id")}
          options={organizations.flatMap(({ organization }) =>
            organization ? [{ value: organization.id, label: organization.name }] : [],
          )}
        />
      </div>
      <div className="flex flex-wrap items-start gap-3">
        <div className="w-44">
          <TextField
            id="date"
            label="日付"
            type="date"
            required
            min={`${year}-01-01`}
            max={`${year}-12-31`}
            value={value.date}
            onChange={(date) => onChange({ date })}
            error={errorOf("date")}
          />
        </div>
        <div className="flex gap-3">
          <div className="w-32">
            <TextField
              id="starts-at"
              label="開始"
              type="time"
              required
              value={value.startsAt}
              onChange={(startsAt) => onChange({ startsAt })}
              error={errorOf("starts_at")}
            />
          </div>
          <div className="w-32">
            <TextField
              id="ends-at"
              label="終了"
              type="time"
              required
              value={value.endsAt}
              onChange={(endsAt) => onChange({ endsAt })}
              error={errorOf("ends_at")}
            />
          </div>
        </div>
        <div className="w-32">
          <DurationField
            id="changeover"
            label="交代時間"
            placeholder="0:00"
            value={value.changeover}
            onChange={(changeover) => onChange({ changeover })}
            error={errorOf("changeover_seconds")}
          />
        </div>
      </div>
    </>
  );
}

import { useQuery } from "@connectrpc/connect-query";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { LocationService } from "@/gen/denpafest/admin/v1/location_pb";

type Props = {
  value: string;
  onChange: (id: string) => void;
  disabled?: boolean;
  error?: string;
};

export function LocationField({ value, onChange, disabled, error }: Props) {
  const locations = useQuery(LocationService.method.listLocations).data?.items ?? [];
  const name = value ? locations.find(({ id }) => id === value)?.content?.name : "未定";
  return (
    <div className="max-w-xs">
      {disabled ? (
        <TextField id="location" label="場所" disabled value={name ?? ""} />
      ) : (
        <SelectField
          id="location"
          label="場所"
          value={value}
          onChange={onChange}
          error={error}
          options={[
            { value: "", label: "未定" },
            ...locations.map(({ id, content }) => ({ value: id, label: content?.name ?? "" })),
          ]}
        />
      )}
    </div>
  );
}

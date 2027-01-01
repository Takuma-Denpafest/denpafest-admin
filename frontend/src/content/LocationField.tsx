import { useQuery } from "@connectrpc/connect-query";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { LocationService } from "@/gen/denpafest/admin/v1/location_pb";

type Props = {
  value: string;
  onChange: (id: string) => void;
  /** 場所を決められる人でなければ、入力できない欄で見せる。 */
  canAssign: boolean;
  error?: string;
};

export function LocationField({ value, onChange, canAssign, error }: Props) {
  const locations = useQuery(LocationService.method.listLocations).data?.items ?? [];
  const name = value ? locations.find(({ id }) => id === value)?.content?.name : "未定";
  return (
    <div className="max-w-xs">
      {canAssign ? (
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
      ) : (
        <TextField id="location" label="場所" disabled value={name ?? ""} />
      )}
    </div>
  );
}

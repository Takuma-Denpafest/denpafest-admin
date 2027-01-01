import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import type { Duration } from "./duration";

type Props = {
  id: string;
  label: string;
  value: Duration;
  onChange: (value: Duration) => void;
  error?: string;
  /** 分だけを入力する */
  minutesOnly?: boolean;
};

/** 長さを分と秒で入力する欄 */
export function DurationField({ id, label, value, onChange, error, minutesOnly }: Props) {
  const input = {
    type: "number",
    min: 0,
    step: 1,
    placeholder: "0",
    className: "w-16 text-right tabular-nums",
    "aria-invalid": !!error,
    "aria-describedby": error ? `${id}-error` : undefined,
  };
  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="contents">
        <span data-slot="field-label" className="text-sm leading-snug font-medium">
          {label}
        </span>
      </legend>
      <div className="flex items-center gap-1.5 text-sm">
        <Input
          {...input}
          id={`${id}-minutes`}
          aria-label={`${label}（分）`}
          max={360}
          value={value.minutes}
          onChange={(event) => onChange({ ...value, minutes: event.target.value })}
        />
        分
        {!minutesOnly && (
          <>
            <Input
              {...input}
              id={`${id}-seconds`}
              aria-label={`${label}（秒）`}
              max={59}
              value={value.seconds}
              onChange={(event) => onChange({ ...value, seconds: event.target.value })}
            />
            秒
          </>
        )}
      </div>
      {error && <FieldError id={`${id}-error`}>{error}</FieldError>}
    </fieldset>
  );
}

import type { ComponentProps } from "react";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";

type Props = Omit<ComponentProps<typeof NativeSelect>, "onChange"> & {
  id: string;
  label: string;
  /** 見出しを読み上げだけにする */
  hideLabel?: boolean;
  error?: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
};

/** 見出しとエラーの付いた選択欄 */
export function SelectField(props: Props) {
  const { id, label, hideLabel, error, options, onChange, ...select } = props;
  return (
    <Field data-invalid={!!error}>
      <FieldLabel htmlFor={id} className={hideLabel ? "sr-only" : undefined}>
        {label}
      </FieldLabel>
      <NativeSelect
        {...select}
        className="w-full"
        id={id}
        onChange={(event) => onChange(event.target.value)}
        aria-invalid={!!error}
        aria-describedby={error ? `${id}-error` : undefined}
      >
        {options.map(({ value, label }) => (
          <NativeSelectOption key={value} value={value}>
            {label}
          </NativeSelectOption>
        ))}
      </NativeSelect>
      {error && <FieldError id={`${id}-error`}>{error}</FieldError>}
    </Field>
  );
}

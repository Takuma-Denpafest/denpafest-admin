import type { ComponentProps } from "react";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";

type Props = Omit<ComponentProps<typeof Input>, "onChange"> & {
  id: string;
  label: string;
  error?: string;
  /** 入力できない欄では要らない */
  onChange?: (value: string) => void;
};

/** 見出しとエラーの付いた1行の入力欄 */
export function TextField({ id, label, error, onChange, ...input }: Props) {
  return (
    <Field data-invalid={!!error}>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Input
        {...input}
        id={id}
        onChange={(event) => onChange?.(event.target.value)}
        aria-invalid={!!error || input["aria-invalid"]}
        aria-describedby={error ? `${id}-error` : undefined}
      />
      {error && <FieldError id={`${id}-error`}>{error}</FieldError>}
    </Field>
  );
}

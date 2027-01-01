import type { ComponentProps } from "react";
import { TextField } from "@/components/TextField";
import { durationPattern, toDuration, toSeconds } from "./duration";

type Props = Omit<ComponentProps<typeof TextField>, "value" | "onChange"> & {
  value: string;
  onChange: (value: string) => void;
};

/** 長さを「5:30」の形で入力する欄 */
export function DurationField({ value, onChange, ...input }: Props) {
  return (
    <TextField
      placeholder="5:30"
      {...input}
      inputMode="numeric"
      autoComplete="off"
      pattern={durationPattern}
      title="5:30のように、分と秒で入力してください"
      className="tabular-nums"
      value={value}
      onChange={onChange}
      onBlur={() => {
        // どう読んだかが分かるように、同じ形にそろえる。
        const seconds = toSeconds(value);
        if (seconds > 0) onChange(toDuration(seconds));
      }}
    />
  );
}

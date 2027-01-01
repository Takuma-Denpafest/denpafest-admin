import type { DescMessage, MessageShape } from "@bufbuild/protobuf";
import { useId, useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Field, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { FieldValue } from "./FieldValue";
import type { ContentField } from "./fields";
import { take } from "./merge";
import type { MergeConflict, Versioned } from "./useSave";

type Props<Desc extends DescMessage> = {
  schema: Desc;
  fields: ContentField<MessageShape<Desc>>[];
  /** 選んだ後に押すボタンの文言 */
  action: string;
  onResolve: (latest: Versioned<Desc>, content: MessageShape<Desc>) => void;
  onCancel: () => void;
};

/** 同じ項目をほかの人も変えていたとき、項目ごとにどちらを残すか選んでもらう。 */
export function ConflictDialog<Desc extends DescMessage>(
  props: Props<Desc> & { conflict: MergeConflict<Desc> | undefined },
) {
  const { conflict, onCancel } = props;
  return (
    <Dialog open={conflict !== undefined} onOpenChange={(open) => !open && onCancel()}>
      <DialogContent className="max-h-[90dvh] overflow-y-auto sm:max-w-2xl">
        {conflict && <Choices {...props} conflict={conflict} />}
      </DialogContent>
    </Dialog>
  );
}

function Choices<Desc extends DescMessage>(props: Props<Desc> & { conflict: MergeConflict<Desc> }) {
  const { schema, conflict, fields, action, onResolve, onCancel } = props;
  const { latest, merged, mine, conflicts } = conflict;
  const [choices, setChoices] = useState<Record<string, "mine" | "theirs">>({});
  const id = useId();
  const ready = conflicts.every((key) => choices[key]);
  const options = [
    { value: "mine", label: "自分の変更", content: mine, other: latest.content },
    { value: "theirs", label: "ほかの人の変更", content: latest.content, other: mine },
  ] as const;

  return (
    <>
      <DialogHeader>
        <DialogTitle>ほかの人が先に保存しました</DialogTitle>
        <DialogDescription>
          同じところが変更されています。どちらを残すか選んでください。
        </DialogDescription>
      </DialogHeader>
      {fields
        .filter(({ key }) => conflicts.includes(key))
        .map((field) => (
          <FieldSet key={field.key}>
            <FieldLegend variant="label">{field.label}</FieldLegend>
            <RadioGroup
              className="grid gap-3 sm:grid-cols-2"
              value={choices[field.key] ?? null}
              onValueChange={(value) =>
                setChoices({ ...choices, [field.key]: value as "mine" | "theirs" })
              }
            >
              {options.map(({ value, label, content, other }) => (
                <FieldLabel key={value} htmlFor={`${id}-${field.key}-${value}`}>
                  <Field orientation="horizontal" className="items-start">
                    <RadioGroupItem id={`${id}-${field.key}-${value}`} value={value} />
                    <div className="flex min-w-0 flex-col gap-2 font-normal">
                      <span className="text-sm text-muted-foreground">{label}</span>
                      <FieldValue
                        field={field}
                        content={content}
                        compare={{ to: other, tone: "different" }}
                      />
                    </div>
                  </Field>
                </FieldLabel>
              ))}
            </RadioGroup>
          </FieldSet>
        ))}
      <DialogFooter>
        <Button variant="outline" onClick={onCancel}>
          編集に戻る
        </Button>
        <Button
          disabled={!ready}
          onClick={() => {
            const kept = conflicts.filter((key) => choices[key] === "mine");
            onResolve(latest, take(schema, merged, mine, kept));
          }}
        >
          {action}
        </Button>
      </DialogFooter>
    </>
  );
}

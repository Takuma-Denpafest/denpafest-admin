import { type ReactNode, type SubmitEvent, useState } from "react";
import { describeError } from "@/api/errors";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { FieldGroup } from "@/components/ui/field";

type Props = {
  trigger: ReactNode;
  /** `trigger` だけでは対象が分からないときの、読み上げ用の名前 */
  label?: string;
  variant?: "default" | "outline" | "ghost";
  title: string;
  action: string;
  pending: boolean;
  error: unknown;
  /** 入力欄。該当する項目の誤りを受け取る */
  children: (errorOf: (field: string) => string | undefined) => ReactNode;
  /** 開くたびに、入力を初めの状態に戻す */
  onOpen: () => void;
  onSubmit: () => Promise<unknown>;
};

/** 少ない項目を入力して保存するダイアログ */
export function FormDialog(props: Props) {
  const { trigger, label, variant = "default", title, action, pending, children } = props;
  const [open, setOpen] = useState(false);
  const error = props.error ? describeError(props.error) : undefined;

  function submit(event: SubmitEvent) {
    event.preventDefault();
    // Reactの木では外側のフォームの中にあることがある。
    event.stopPropagation();
    if (pending) return;
    props.onSubmit().then(
      () => setOpen(false),
      () => {}, // `error` として表示する。
    );
  }

  return (
    <Dialog
      open={open}
      onOpenChange={(open) => {
        if (open) props.onOpen();
        setOpen(open);
      }}
    >
      <DialogTrigger render={<Button variant={variant} aria-label={label} />}>
        {trigger}
      </DialogTrigger>
      <DialogContent>
        <form onSubmit={submit} className="flex flex-col gap-4">
          <DialogHeader>
            <DialogTitle className="wrap-anywhere">{title}</DialogTitle>
          </DialogHeader>
          <FieldGroup>
            {children((field) => (error?.field === field ? error.message : undefined))}
          </FieldGroup>
          {error && !error.field && !error.notLoggedIn && <ErrorAlert error={props.error} />}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setOpen(false)}>
              やめる
            </Button>
            <Button type="submit" disabled={pending}>
              {action}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

import { type ReactNode, useState } from "react";
import { ErrorAlert } from "@/components/ErrorAlert";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";

type Props = {
  /** 確認を開くボタン */
  children: ReactNode;
  /** 確認を開くボタンだけでは対象が分からないときの、読み上げ用の名前 */
  label?: string;
  variant?: "outline" | "ghost";
  title: string;
  description: ReactNode;
  /** 実行するボタンの文字 */
  action: string;
  onConfirm: () => Promise<unknown>;
};

/** 対象と影響を確かめてから実行するボタン */
export function ConfirmButton(props: Props) {
  const { children, label, variant = "outline", title, description, action, onConfirm } = props;
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>();

  async function run() {
    setPending(true);
    setError(undefined);
    try {
      await onConfirm();
      setOpen(false);
    } catch (error) {
      setError(error);
    } finally {
      setPending(false);
    }
  }

  return (
    <AlertDialog
      open={open}
      onOpenChange={(open) => {
        setOpen(open);
        setError(undefined);
      }}
    >
      <AlertDialogTrigger render={<Button variant={variant} aria-label={label} />}>
        {children}
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle className="wrap-anywhere">{title}</AlertDialogTitle>
          <AlertDialogDescription>{description}</AlertDialogDescription>
        </AlertDialogHeader>
        {error !== undefined && <ErrorAlert error={error} />}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={pending}>やめる</AlertDialogCancel>
          <Button variant="destructive" disabled={pending} onClick={run}>
            {action}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

import { useQueryClient } from "@tanstack/react-query";
import { useSyncExternalStore } from "react";
import { describeError } from "@/api/errors";
import { LoginForm } from "@/auth/LoginForm";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

/**
 * 作業の途中でログインが切れたら、画面を移らずにログインし直してもらう。
 * 入力中の内容は後ろの画面に残る。
 */
export function SessionExpiredDialog() {
  const client = useQueryClient();
  const queries = client.getQueryCache();
  const mutations = client.getMutationCache();
  const expired = useSyncExternalStore(
    (notify) => {
      const stopQueries = queries.subscribe(notify);
      const stopMutations = mutations.subscribe(notify);
      return () => {
        stopQueries();
        stopMutations();
      };
    },
    () =>
      [...queries.getAll(), ...mutations.getAll()].some(
        ({ state }) => state.error !== null && describeError(state.error).notLoggedIn,
      ),
  );

  function resume() {
    // 失敗した保存の記録を消す。保存は本人がもう一度押す。
    for (const mutation of mutations.getAll()) {
      if (mutation.state.error && describeError(mutation.state.error).notLoggedIn) {
        mutations.remove(mutation);
      }
    }
    return client.invalidateQueries();
  }

  return (
    <Dialog open={expired}>
      <DialogContent showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>もう一度ログインしてください</DialogTitle>
          <DialogDescription>
            ログインの期限が切れました。入力中の内容は残っています。
          </DialogDescription>
        </DialogHeader>
        <LoginForm onSuccess={resume} />
      </DialogContent>
    </Dialog>
  );
}

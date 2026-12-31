import { useMutation } from "@connectrpc/connect-query";
import { type SubmitEvent, useState } from "react";
import { describeError } from "@/api/errors";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";

export function LoginForm({ onSuccess }: { onSuccess: () => void }) {
  const [password, setPassword] = useState("");
  const [visible, setVisible] = useState(false);
  const login = useMutation(AuthService.method.login, { onSuccess });

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!login.isPending) login.mutate({ password });
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <Field data-invalid={login.isError}>
        <FieldLabel htmlFor="password">パスワード</FieldLabel>
        <div className="flex gap-2">
          <Input
            id="password"
            type={visible ? "text" : "password"}
            autoComplete="current-password"
            autoCapitalize="none"
            spellCheck={false}
            required
            autoFocus
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            aria-invalid={login.isError}
            aria-describedby={login.isError ? "password-error" : undefined}
          />
          <Button
            type="button"
            variant="outline"
            className="w-14"
            aria-label={visible ? "パスワードを隠す" : "パスワードを表示"}
            onClick={() => setVisible(!visible)}
          >
            {visible ? "隠す" : "表示"}
          </Button>
        </div>
        {login.isError && (
          <FieldError id="password-error">{describeError(login.error).message}</FieldError>
        )}
      </Field>
      <Button type="submit" disabled={login.isPending}>
        ログイン
      </Button>
    </form>
  );
}

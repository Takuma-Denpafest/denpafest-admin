import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { Button } from "@/components/ui/button";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";

export function LogoutButton() {
  const client = useQueryClient();
  const navigate = useNavigate();
  const logout = useMutation(AuthService.method.logout, {
    onSuccess: async () => {
      await navigate({ to: "/login" });
      // 次にログインした人へ、前の人のデータを見せない。
      client.clear();
    },
  });
  return (
    <Button variant="ghost" size="sm" disabled={logout.isPending} onClick={() => logout.mutate({})}>
      {logout.isError ? "ログアウトを再試行" : "ログアウト"}
    </Button>
  );
}

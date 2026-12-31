import { useQuery } from "@connectrpc/connect-query";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";

/** ログイン中の団体と、できること */
export function useSession() {
  return useQuery(AuthService.method.getSession);
}

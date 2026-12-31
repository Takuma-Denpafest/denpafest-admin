import type { Transport } from "@connectrpc/connect";
import { createQueryOptions, useQuery } from "@connectrpc/connect-query";
import type { QueryClient } from "@tanstack/react-query";
import { redirect } from "@tanstack/react-router";
import { describeError } from "@/api/errors";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";

/** ログイン中の団体、操作している年度と、できること */
export function useSession() {
  return useQuery(AuthService.method.getSession);
}

/** 画面を開く前に読み込む。ログインしていなければログイン画面へ移る。 */
export async function loadSession(client: QueryClient, transport: Transport, href: string) {
  try {
    return await client.ensureQueryData(
      createQueryOptions(AuthService.method.getSession, {}, { transport }),
    );
  } catch (error) {
    if (!describeError(error).notLoggedIn) throw error;
    throw redirect({ to: "/login", search: href === "/" ? {} : { next: href }, replace: true });
  }
}

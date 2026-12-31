import { Code, ConnectError } from "@connectrpc/connect";
import { QueryClient } from "@tanstack/react-query";

export function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        // 一時的な不通だけやり直す。保存は二重に送らないよう、自動では再送しない。
        retry: (count, error) => count < 2 && ConnectError.from(error).code === Code.Unavailable,
      },
    },
  });
}

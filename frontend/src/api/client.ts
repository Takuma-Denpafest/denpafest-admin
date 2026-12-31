import { Code, ConnectError, type Transport } from "@connectrpc/connect";
import { createConnectTransport } from "@connectrpc/connect-web";
import { QueryClient } from "@tanstack/react-query";

/** 年度を指定しない接続。サーバーが公開中か最新の年度を選ぶ。 */
export const defaultTransport = createConnectTransport({ baseUrl: "/api" });

const transports = new Map<string, Transport>();

/** 年度を指定した接続。読み込んだデータは接続ごとに分かれるので、年度の間で混ざらない。 */
export function transportFor(year: string) {
  let transport = transports.get(year);
  if (!transport) {
    transport = createConnectTransport({
      baseUrl: "/api",
      interceptors: [
        (next) => (request) => {
          request.header.set("festival-year", year);
          return next(request);
        },
      ],
    });
    transports.set(year, transport);
  }
  return transport;
}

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

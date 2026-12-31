import { Code, ConnectError, createRouterTransport } from "@connectrpc/connect";
import { TransportProvider } from "@connectrpc/connect-query";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { StatusService } from "../gen/denpafest/admin/v1/status_pb";
import { StatusView } from "./StatusView";

type GetStatus = () => {
  serverVersion: string;
  publishedFestival?: { year: number; name: string };
};

function show(getStatus: GetStatus) {
  const transport = createRouterTransport(({ service }) => {
    service(StatusService, { getStatus });
  });
  render(
    <TransportProvider transport={transport}>
      <QueryClientProvider client={new QueryClient()}>
        <StatusView />
      </QueryClientProvider>
    </TransportProvider>,
  );
}

afterEach(cleanup);

test("公開中の年度を表示する", async () => {
  show(() => ({
    serverVersion: "0.1.0",
    publishedFestival: { year: 2027, name: "テスト電波祭" },
  }));
  expect(await screen.findByText("2027年 テスト電波祭")).toBeTruthy();
});

test("公開中の年度がないことを表示する", async () => {
  show(() => ({ serverVersion: "0.1.0" }));
  expect(await screen.findByText("まだありません")).toBeTruthy();
});

test("つながらないときは再試行できる", async () => {
  let connected = false;
  show(() => {
    if (!connected) throw new ConnectError("database unavailable", Code.Unavailable);
    return { serverVersion: "0.1.0" };
  });
  const retry = await screen.findByRole("button", { name: "再試行" });
  connected = true;
  fireEvent.click(retry);
  expect(await screen.findByText("まだありません")).toBeTruthy();
});

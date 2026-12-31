import { Code, ConnectError, createRouterTransport } from "@connectrpc/connect";
import { TransportProvider, useMutation } from "@connectrpc/connect-query";
import { QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { createQueryClient } from "@/api/client";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";
import { ErrorInfoSchema, ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";
import { SessionExpiredDialog } from "./SessionExpiredDialog";

afterEach(cleanup);

function Form() {
  const create = useMutation(OrganizationService.method.createOrganization);
  return (
    <>
      <input aria-label="団体名" defaultValue="" />
      <button type="button" onClick={() => create.mutate({})}>
        保存
      </button>
    </>
  );
}

test("保存でログイン切れになっても、入力を残してログインし直せる", async () => {
  const transport = createRouterTransport(({ service }) => {
    service(AuthService, { login: () => ({}) });
    service(OrganizationService, {
      createOrganization: () => {
        throw new ConnectError("not logged in", Code.Unauthenticated, undefined, [
          { desc: ErrorInfoSchema, value: { reason: ErrorReason.NOT_LOGGED_IN } },
        ]);
      },
    });
  });
  render(
    <TransportProvider transport={transport}>
      <QueryClientProvider client={createQueryClient()}>
        <Form />
        <SessionExpiredDialog />
      </QueryClientProvider>
    </TransportProvider>,
  );
  const input = screen.getByLabelText<HTMLInputElement>("団体名");
  fireEvent.change(input, { target: { value: "模擬店A" } });
  fireEvent.click(screen.getByText("保存"));

  fireEvent.change(await screen.findByLabelText("パスワード"), { target: { value: "pass" } });
  fireEvent.click(screen.getByRole("button", { name: "ログイン" }));
  await waitFor(() => expect(screen.queryByLabelText("パスワード")).toBeNull());
  expect(input.value).toBe("模擬店A");
});

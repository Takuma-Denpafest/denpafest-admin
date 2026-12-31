import { createFileRoute, redirect } from "@tanstack/react-router";
import { loadSession } from "@/auth/session";
import { LoadError } from "@/components/LoadError";

/** 公開中の年度、なければ最も新しい年度を開く。 */
export const Route = createFileRoute("/")({
  beforeLoad: async ({ context: { queryClient, transport }, location }) => {
    const { festival } = await loadSession(queryClient, transport, location.href);
    throw redirect({
      to: "/$year",
      params: { year: String(festival?.year) },
      replace: true,
    });
  },
  errorComponent: LoadError,
});

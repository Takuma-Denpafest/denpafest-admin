import { create } from "@bufbuild/protobuf";
import { Code, ConnectError } from "@connectrpc/connect";
import { errorFromJson } from "@connectrpc/connect/protocol-connect";
import { useIsMutating, useMutation } from "@tanstack/react-query";
import { useParams } from "@tanstack/react-router";
import { ErrorInfoSchema, ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";

export const ACCEPTED_TYPES = "image/jpeg,image/png,image/webp";
export const MAX_IMAGES = 10;
const MAX_BYTES = 10 * 1024 * 1024;
const MUTATION_KEY = ["uploadImage"];

/** 操作している年度での、写真のURL */
export function useImageUrl() {
  const { year } = useParams({ from: "/$year" });
  return (id: string) => `/api/images/${id}?${new URLSearchParams({ year })}`;
}

type Upload = { files: File[]; onUploaded: (id: string) => void };

type Failure = { name: string; error: ConnectError };

/** 送れなかった写真と、それぞれの理由。エラーとしての内容は最初のもの */
export class UploadError extends ConnectError {
  readonly failures: Failure[];

  constructor(first: Failure, ...others: Failure[]) {
    const { error } = first;
    super(error.rawMessage, error.code, error.metadata, undefined, error);
    this.details = error.details;
    this.failures = [first, ...others];
  }
}

/** 選んだ写真を順に送る。読めないものがあっても、残りは送る。 */
export function useUpload(organizationId: string) {
  const { year } = useParams({ from: "/$year" });
  return useMutation<void, UploadError, Upload>({
    mutationKey: MUTATION_KEY,
    mutationFn: async ({ files, onUploaded }) => {
      const failures: Failure[] = [];
      for (const file of files) {
        try {
          onUploaded(await uploadImage(year, organizationId, file));
        } catch (error) {
          failures.push({ name: file.name, error: ConnectError.from(error) });
        }
      }
      const [first, ...others] = failures;
      if (first) throw new UploadError(first, ...others);
    },
  });
}

/** 写真を送っている間は、付け忘れて保存しないように待ってもらう。 */
export function useIsUploading() {
  return useIsMutating({ mutationKey: MUTATION_KEY }) > 0;
}

/** 送った写真のIDを返す。失敗は、RPCと同じ形のエラーにする。 */
export async function uploadImage(year: string, organizationId: string, file: File) {
  // 大きすぎるものは、送り終わる前にサーバーが切断するので、先に調べる。
  if (file.size > MAX_BYTES) {
    throw new ConnectError("image too large", Code.ResourceExhausted, undefined, [
      {
        desc: ErrorInfoSchema,
        value: create(ErrorInfoSchema, { reason: ErrorReason.IMAGE_TOO_LARGE }),
      },
    ]);
  }
  const query = new URLSearchParams({ year, organization_id: organizationId });
  const response = await fetch(`/api/images?${query}`, { method: "POST", body: file });
  if (response.ok) {
    const { id }: { id: string } = await response.json();
    return id;
  }
  const fallback = new ConnectError(response.statusText, Code.Unavailable, response.headers);
  const body = await response.json().catch(() => {
    throw fallback;
  });
  throw errorFromJson(body, response.headers, fallback);
}

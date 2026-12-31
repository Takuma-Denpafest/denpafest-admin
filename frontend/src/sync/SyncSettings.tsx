import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { FormDialog } from "@/components/FormDialog";
import { FormSection } from "@/components/FormSection";
import { TextField } from "@/components/TextField";
import { type GetSyncStatusResponse, SyncService } from "@/gen/denpafest/admin/v1/sync_pb";

type Props = { status: GetSyncStatusResponse };

export function SyncSettings({ status }: Props) {
  const { settings } = status;
  return (
    <FormSection title="設定">
      <div className="flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <h3 className="font-medium">同期の間隔</h3>
          <p>{settings?.intervalMinutes}分</p>
        </div>
        <EditInterval status={status} />
      </div>
      <div className="flex flex-wrap items-center gap-3 border-t pt-4">
        <div className="mr-auto min-w-0">
          <h3 className="font-medium">同期先</h3>
          {settings?.endpoint ? (
            <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-1">
              <dt className="text-muted-foreground">エンドポイント</dt>
              <dd className="wrap-anywhere">{settings.endpoint}</dd>
              <dt className="text-muted-foreground">バケット</dt>
              <dd className="wrap-anywhere">{settings.bucket}</dd>
            </dl>
          ) : (
            <p className="text-muted-foreground">未設定</p>
          )}
        </div>
        <EditDestination status={status} />
      </div>
    </FormSection>
  );
}

function EditInterval({ status }: Props) {
  const [version, setVersion] = useState(0n);
  const [minutes, setMinutes] = useState("");
  const client = useQueryClient();
  const update = useMutation(SyncService.method.updateSyncInterval, {
    onSettled: () => client.invalidateQueries(),
  });
  return (
    <FormDialog
      trigger="変更"
      label="同期の間隔を変更"
      variant="outline"
      title="同期の間隔を変更"
      action="保存"
      pending={update.isPending}
      error={update.error}
      onOpen={() => {
        setVersion(status.settingsVersion);
        setMinutes(String(status.settings?.intervalMinutes ?? ""));
        update.reset();
      }}
      onSubmit={() => update.mutateAsync({ version, intervalMinutes: Number(minutes) })}
    >
      {(errorOf) => (
        <TextField
          id="interval"
          label="間隔（分）"
          type="number"
          min={1}
          max={1440}
          required
          value={minutes}
          onChange={setMinutes}
          error={errorOf("interval_minutes")}
        />
      )}
    </FormDialog>
  );
}

const empty = { endpoint: "", bucket: "", accessKeyId: "", secretAccessKey: "" };

function EditDestination({ status }: Props) {
  const { endpoint = "", bucket = "" } = status.settings ?? {};
  const isNew = !endpoint;
  const [version, setVersion] = useState(0n);
  const [form, setForm] = useState(empty);
  const client = useQueryClient();
  const update = useMutation(SyncService.method.updateSyncDestination, {
    onSettled: () => client.invalidateQueries(),
  });
  const change = (part: Partial<typeof empty>) => {
    setForm({ ...form, ...part });
    if (update.error) update.reset();
  };
  // 片方だけを入れたときは、もう片方も必要になる。
  const needsKeys = isNew || !!form.accessKeyId || !!form.secretAccessKey;
  const keyPlaceholder = isNew ? undefined : "設定済み（変えるときだけ入力）";

  return (
    <FormDialog
      trigger={isNew ? "設定" : "変更"}
      label={isNew ? "同期先を設定" : "同期先を変更"}
      variant="outline"
      title={isNew ? "同期先を設定" : "同期先を変更"}
      action="接続を確かめて保存"
      pending={update.isPending}
      error={update.error}
      onOpen={() => {
        setVersion(status.settingsVersion);
        setForm({ ...empty, endpoint, bucket });
        update.reset();
      }}
      onSubmit={() => update.mutateAsync({ version, ...form })}
    >
      {(errorOf) => (
        <>
          <TextField
            id="endpoint"
            label="エンドポイント（バケット名を除いたURL）"
            type="url"
            required
            placeholder="https://アカウントID.r2.cloudflarestorage.com"
            autoComplete="off"
            value={form.endpoint}
            onChange={(endpoint) => change({ endpoint })}
            error={errorOf("endpoint")}
          />
          <TextField
            id="bucket"
            label="バケット"
            required
            autoComplete="off"
            value={form.bucket}
            onChange={(bucket) => change({ bucket })}
            error={errorOf("bucket")}
          />
          <TextField
            id="access-key-id"
            label="アクセスキーID"
            required={needsKeys}
            placeholder={keyPlaceholder}
            autoComplete="off"
            value={form.accessKeyId}
            onChange={(accessKeyId) => change({ accessKeyId })}
            error={errorOf("access_key_id")}
          />
          <TextField
            id="secret-access-key"
            label="シークレットアクセスキー"
            type="password"
            required={needsKeys}
            placeholder={keyPlaceholder}
            autoComplete="new-password"
            value={form.secretAccessKey}
            onChange={(secretAccessKey) => change({ secretAccessKey })}
            error={errorOf("secret_access_key")}
          />
          <p role="status" className="text-sm text-muted-foreground">
            {update.isPending
              ? "接続を確かめています"
              : "保存すると、次の同期でバケットの json/ にある公開JSON 8個を上書きします。"}
          </p>
        </>
      )}
    </FormDialog>
  );
}

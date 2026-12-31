import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import { useSession } from "@/auth/session";
import { ConfirmButton } from "@/components/ConfirmButton";
import { FormDialog } from "@/components/FormDialog";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Reorder } from "@/components/Reorder";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableRow } from "@/components/ui/table";
import {
  type ListLocationsResponse_Item,
  LocationService,
} from "@/gen/denpafest/admin/v1/location_pb";

export const Route = createFileRoute("/$year/locations/")({ component: LocationList });

function LocationList() {
  const canEdit = useSession().data?.canEditFestival;
  const list = useQuery(LocationService.method.listLocations);
  const [reordering, setReordering] = useState(false);
  const client = useQueryClient();
  const reorder = useMutation(LocationService.method.reorderLocations, {
    onSuccess: async () => {
      // 前の順番が一瞬見えないように、読み直してから一覧に戻る。
      await client.invalidateQueries();
      setReordering(false);
    },
    onError: () => client.invalidateQueries(),
  });
  const items = list.data?.items ?? [];

  if (reordering) {
    return (
      <>
        <PageHeader title="場所の並べ替え" />
        <Reorder
          // 追加や削除があったら、最新の一覧からやり直してもらう。
          key={items.map(({ id }) => id).join()}
          items={items.map(({ id, content }) => ({ id, name: content?.name ?? "" }))}
          pending={reorder.isPending}
          error={reorder.error}
          onSave={(ids) => reorder.mutate({ ids })}
          onCancel={() => setReordering(false)}
        />
      </>
    );
  }

  return (
    <>
      <PageHeader title="場所">
        {canEdit && (
          <>
            {items.length > 1 && (
              <Button
                variant="outline"
                onClick={() => {
                  reorder.reset();
                  setReordering(true);
                }}
              >
                並べ替え
              </Button>
            )}
            <AddLocation />
          </>
        )}
      </PageHeader>
      <QueryStatus query={list} />
      {list.data && items.length === 0 && (
        <p>場所はまだありません。追加すると、出展に割り当てられます。</p>
      )}
      {items.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableBody>
              {items.map((item) => (
                <LocationRow key={item.id} item={item} canEdit={canEdit} />
              ))}
            </TableBody>
          </Table>
        </Panel>
      )}
    </>
  );
}

function AddLocation() {
  const [id, setId] = useState("");
  const [name, setName] = useState("");
  const client = useQueryClient();
  const create = useMutation(LocationService.method.createLocation, {
    onSuccess: () => client.invalidateQueries(),
  });
  return (
    <FormDialog
      trigger="場所を追加"
      title="場所を追加"
      action="追加"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        // 押し直しても2つできないように、IDは開いたときに決める。
        setId(uuidv7());
        setName("");
        create.reset();
      }}
      onSubmit={() => create.mutateAsync({ id, content: { name } })}
    >
      {(errorOf) => (
        <TextField
          id="name"
          label="名前"
          required
          maxLength={100}
          autoComplete="off"
          value={name}
          onChange={setName}
          error={errorOf("name")}
        />
      )}
    </FormDialog>
  );
}

function LocationRow(props: { item: ListLocationsResponse_Item; canEdit?: boolean }) {
  const { item, canEdit } = props;
  const name = item.content?.name ?? "";
  const client = useQueryClient();
  const remove = useMutation(LocationService.method.deleteLocation, {
    onSettled: () => client.invalidateQueries(),
  });
  return (
    <TableRow>
      <TableCell className="truncate" title={name}>
        {name}
      </TableCell>
      {canEdit && (
        <TableCell className="w-52 text-right">
          <RenameLocation item={item} />
          <ConfirmButton
            variant="ghost"
            label={`${name}を削除`}
            title={`「${name}」を削除しますか？`}
            description="監査ログから元に戻せます。"
            action="削除"
            onConfirm={() => remove.mutateAsync({ id: item.id, version: item.version })}
          >
            削除
          </ConfirmButton>
        </TableCell>
      )}
    </TableRow>
  );
}

function RenameLocation({ item }: { item: ListLocationsResponse_Item }) {
  // 開いている間に一覧が新しくなっても、気づかずに上書きしないよう、開いたときの版を使う。
  const [opened, setOpened] = useState(item);
  const [name, setName] = useState("");
  const list = useQuery(LocationService.method.listLocations, {}, { enabled: false });
  const client = useQueryClient();
  const update = useMutation(LocationService.method.updateLocation, {
    onSuccess: () => client.invalidateQueries(),
    onError: async () => {
      // ほかの人が先に変えていたら、見出しに最新の名前を出し、もう一度押せば保存できるようにする。
      const latest = (await list.refetch()).data?.items.find(({ id }) => id === item.id);
      if (latest) setOpened(latest);
    },
  });
  return (
    <FormDialog
      trigger="名前を変更"
      label={`${item.content?.name}の名前を変更`}
      variant="ghost"
      title={`「${opened.content?.name}」の名前を変更`}
      action="保存"
      pending={update.isPending}
      error={update.error}
      onOpen={() => {
        setOpened(item);
        setName(item.content?.name ?? "");
        update.reset();
      }}
      onSubmit={() =>
        update.mutateAsync({ id: item.id, version: opened.version, content: { name } })
      }
    >
      {(errorOf) => (
        <TextField
          id="name"
          label="名前"
          required
          maxLength={100}
          autoComplete="off"
          value={name}
          onChange={setName}
          error={errorOf("name")}
        />
      )}
    </FormDialog>
  );
}

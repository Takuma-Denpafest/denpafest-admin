import type { DescMessage, MessageShape } from "@bufbuild/protobuf";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { describeError } from "@/api/errors";
import { ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";
import { merge } from "./merge";

export type Versioned<Desc extends DescMessage> = {
  version: bigint;
  content: MessageShape<Desc>;
};

/** 同じ項目をほかの人が先に変えていて、どちらを残すか選んでもらう必要がある。 */
export class MergeConflict<Desc extends DescMessage> extends Error {
  constructor(
    /** 選んだ後の保存は、この版に対して行う */
    readonly latest: Versioned<Desc>,
    /** ぶつかっていない変更を合わせ、ぶつかった項目は相手のままにした内容 */
    readonly merged: MessageShape<Desc>,
    readonly mine: MessageShape<Desc>,
    readonly conflicts: string[],
  ) {
    super("merge conflict");
  }
}

type Options<Desc extends DescMessage> = {
  schema: Desc;
  load: () => Promise<Versioned<Desc>>;
  save: (value: Versioned<Desc>) => Promise<unknown>;
  /** 保存した後の、最新の内容を受け取る */
  onSaved: (saved: Versioned<Desc>, withOthers: boolean) => void;
};

type Edit<Desc extends DescMessage> = {
  opened: Versioned<Desc>;
  content: MessageShape<Desc>;
};

const MAX_ATTEMPTS = 3;

/** 開いたときの版に対して保存する。先に変えた人がいれば、項目ごとに合わせて保存し直す。 */
export function useSave<Desc extends DescMessage>(options: Options<Desc>) {
  const client = useQueryClient();
  const mutation = useMutation({
    mutationFn: async ({ opened, content }: Edit<Desc>) => {
      const { schema, load, save } = options;
      let base = opened;
      let mine = content;
      for (let attempt = 1; ; attempt++) {
        try {
          await save({ version: base.version, content: mine });
          return { saved: await load(), withOthers: attempt > 1 };
        } catch (error) {
          const conflicted = describeError(error).reason === ErrorReason.CONFLICT;
          if (!conflicted || attempt === MAX_ATTEMPTS) throw error;
        }
        const latest = await load();
        const merged = merge(schema, base.content, mine, latest.content);
        if (merged.conflicts.length > 0) {
          throw new MergeConflict(latest, merged.content, mine, merged.conflicts);
        }
        base = latest;
        mine = merged.content;
      }
    },
    onSuccess: ({ saved, withOthers }) => {
      options.onSaved(saved, withOthers);
      // 一覧や、ほかの画面に出ている名前も新しくする。
      return client.invalidateQueries();
    },
  });
  const { error, isPending, mutate, reset } = mutation;
  const conflict = error instanceof MergeConflict ? (error as MergeConflict<Desc>) : undefined;
  return { conflict, error: conflict ? null : error, isPending, mutate, reset };
}

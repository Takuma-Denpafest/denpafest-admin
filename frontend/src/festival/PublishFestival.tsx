import { useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { transportFor } from "@/api/client";
import { ConfirmButton } from "@/components/ConfirmButton";
import {
  type Festival,
  FestivalService,
  FestivalStatus,
} from "@/gen/denpafest/admin/v1/festival_pb";

type Props = { festival: Festival; festivals: Festival[] };

/** 準備中の年度を公開中にする。それまでの年度は確定する。 */
export function PublishFestival({ festival, festivals }: Props) {
  const { name, year } = festival;
  const closing = festivals.find(({ status }) => status === FestivalStatus.PUBLISHED);
  const client = useQueryClient();
  const publish = useMutation(FestivalService.method.publishFestival, {
    // 開いている年度ではなく、選んだ年度を操作する。
    transport: transportFor(String(year)),
    onSettled: () => client.invalidateQueries(),
  });
  return (
    // 行全体を覆うリンクより手前に置く。
    <span className="relative z-10">
      <ConfirmButton
        label={`${name}を公開する`}
        title={`「${name}」を公開しますか？`}
        description={
          closing
            ? `公開JSONの内容が、次の同期でこの年度に入れ替わります。公開中の「${closing.name}」は確定します。だれも編集や巻き戻しができなくなり、団体のパスワードも使えなくなります。取り消せません。`
            : "公開にした出展などが、次の同期から公開JSONに出ます。準備中には戻せません。"
        }
        action="公開する"
        onConfirm={() => publish.mutateAsync({ closingYear: closing?.year ?? 0 })}
      >
        公開する
      </ConfirmButton>
    </span>
  );
}

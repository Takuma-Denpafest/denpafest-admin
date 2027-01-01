import { useQuery } from "@connectrpc/connect-query";
import { Link } from "@tanstack/react-router";
import { formatDay } from "@/content/dates";
import { KaraokeService } from "@/gen/denpafest/admin/v1/karaoke_pb";

/** カラオケは自分の日付を持つので、同じ日だったなら、変えるかを確かめてもらう。 */
export function KaraokeNotice({ from, to }: { from: string; to: string }) {
  const karaoke = useQuery(KaraokeService.method.getKaraoke).data?.content;
  if (from === to || karaoke?.date !== from) return null;
  return (
    <p className="text-sm text-warning">
      <Link from="/$year" to="/$year/karaoke" className="underline underline-offset-4">
        カラオケ
      </Link>
      の日付は{formatDay(from)}のまま変わりません。
    </p>
  );
}

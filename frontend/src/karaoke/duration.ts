/** 入力できる形。「5:30」のほか、「:」を打ちにくいスマホのために「530」も受ける。「5」は5分 */
export const durationPattern =
  "[0-9０-９]{1,3}[:：][0-5０-５][0-9０-９]|[0-9０-９]{1,2}|[0-9０-９]{1,2}[0-5０-５][0-9０-９]";

/** 秒数を「5:30」の形にする。0は空にする。 */
export function toDuration(total: number) {
  return total === 0 ? "" : `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}

/** 空や、入力の途中で読めないものは0にする。 */
export function toSeconds(text: string) {
  if (!new RegExp(`^(?:${durationPattern})$`).test(text)) return 0;
  const digits = text.normalize("NFKC").replace(":", "");
  return digits.length <= 2
    ? Number(digits) * 60
    : Number(digits.slice(0, -2)) * 60 + Number(digits.slice(-2));
}

/** 「4分32秒」の形にする。 */
export function formatDuration(total: number) {
  const [minutes, seconds] = [Math.floor(total / 60), total % 60];
  return [minutes && `${minutes}分`, seconds && `${seconds}秒`].filter(Boolean).join("");
}

/** 各行の始まりと終わりを、大会の開始からの秒数で出す。サーバーの `KaraokeContent::schedule` と同じ決め方 */
export function schedule(entries: { seconds: number; isBreak: boolean }[], changeover: number) {
  let next = 0;
  return entries.map(({ seconds, isBreak }, index) => {
    const previous = entries[index - 1];
    // 交代時間は、曲と曲の間だけに入る。
    const start = previous && !previous.isBreak && !isBreak ? next + changeover : next;
    next = start + seconds;
    return { start, end: next };
  });
}

/** HH:MM に秒数を足して、HH:MM:SS にする。 */
export function addSeconds(time: string, seconds: number) {
  const [hours = 0, minutes = 0] = time.split(":").map(Number);
  const total = (hours * 60 + minutes) * 60 + seconds;
  return [Math.floor(total / 3600), Math.floor(total / 60) % 60, total % 60]
    .map((part) => String(part).padStart(2, "0"))
    .join(":");
}

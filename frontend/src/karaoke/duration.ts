/** 長さの入力の途中。消して打ち直せるように文字で持つ。空は0と同じ */
export type Duration = { minutes: string; seconds: string };

export function toDuration(total: number): Duration {
  if (total === 0) return { minutes: "", seconds: "" };
  return { minutes: String(Math.floor(total / 60)), seconds: String(total % 60) };
}

export function toSeconds({ minutes, seconds }: Duration) {
  return Number(minutes) * 60 + Number(seconds);
}

/** 「4分32秒」の形にする。 */
export function formatDuration(total: number) {
  const { minutes, seconds } = toDuration(total);
  return [Number(minutes) && `${minutes}分`, Number(seconds) && `${seconds}秒`]
    .filter(Boolean)
    .join("");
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

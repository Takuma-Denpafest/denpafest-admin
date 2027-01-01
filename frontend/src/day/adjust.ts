/** 開催日の開場と閉場（HH:MM） */
export type Hours = { opensAt: string; closesAt: string };
/** 出展や企画の、始まりと終わり（HH:MM） */
export type Times = { startsAt: string; endsAt: string };

/** 開場時間を変えたときの、1つの時刻の直し方 */
export type Plans = {
  /** そのまま。はみ出すならない */
  keep?: Times;
  /** はみ出す分だけを縮める。新しい開場時間とまったく重ならないならない */
  trim?: Times;
  /** 前の開場や閉場と同じ時刻だったので、新しい時刻まで広げる */
  stretch?: Times;
};

export type Choice = { plan: keyof Plans } | { plan: "manual"; times: Times };

export function isValid({ opensAt, closesAt }: Hours) {
  return opensAt !== "" && closesAt !== "" && opensAt < closesAt;
}

/** HH:MMの文字は、そのまま早い順に比べられる。 */
export function plansFor(times: Times, from: Hours, to: Hours): Plans {
  const trimmed = {
    // biome-ignore lint/complexity/useMathMinMax: 数値ではなく文字を比べる
    startsAt: times.startsAt < to.opensAt ? to.opensAt : times.startsAt,
    // biome-ignore lint/complexity/useMathMinMax: 数値ではなく文字を比べる
    endsAt: times.endsAt > to.closesAt ? to.closesAt : times.endsAt,
  };
  if (trimmed.startsAt >= trimmed.endsAt) return {};
  const stretched = {
    startsAt: times.startsAt === from.opensAt ? to.opensAt : trimmed.startsAt,
    endsAt: times.endsAt === from.closesAt ? to.closesAt : trimmed.endsAt,
  };
  return {
    ...(same(trimmed, times) ? { keep: times } : { trim: trimmed }),
    ...(!same(stretched, trimmed) && { stretch: stretched }),
  };
}

/** 直し方を選べるもの。ほかは、変えずにそのまま使う。 */
export function isAffected({ keep, stretch }: Plans) {
  return !keep || !!stretch;
}

/** 選んだ直し方。開場時間を変えて選べなくなったら、広げない直し方に戻す。 */
export function resolve(plans: Plans, choice?: Choice): Choice {
  if (!isAffected(plans)) return { plan: "keep" };
  if (choice?.plan === "manual" || (choice && plans[choice.plan])) return choice;
  if (plans.keep) return { plan: "keep" };
  if (plans.trim) return { plan: "trim" };
  return { plan: "manual", times: { startsAt: "", endsAt: "" } };
}

export function timesOf(plans: Plans, choice: Choice, current: Times): Times {
  return choice.plan === "manual" ? choice.times : (plans[choice.plan] ?? current);
}

function same(a: Times, b: Times) {
  return a.startsAt === b.startsAt && a.endsAt === b.endsAt;
}

const dateTime = new Intl.DateTimeFormat("ja-JP", {
  dateStyle: "medium",
  timeStyle: "short",
  timeZone: "Asia/Tokyo",
});

export function formatDateTime(date: Date) {
  return dateTime.format(date);
}

const day = new Intl.DateTimeFormat("ja-JP", {
  month: "long",
  day: "numeric",
  weekday: "short",
  timeZone: "UTC",
});

/** YYYY-MM-DD を「11月6日(土)」の形にする。 */
export function formatDay(date: string) {
  return day.format(new Date(`${date}T00:00:00Z`));
}

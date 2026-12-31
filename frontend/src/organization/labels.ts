import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

export const organizationTypeLabels: Record<OrganizationType, string> = {
  [OrganizationType.UNSPECIFIED]: "不明",
  [OrganizationType.COMMERCIAL]: "営利",
  [OrganizationType.NON_COMMERCIAL]: "非営利",
  [OrganizationType.ADMIN]: "実行委員",
  [OrganizationType.NO_BOOTH]: "出展なし",
};

const dateTime = new Intl.DateTimeFormat("ja-JP", {
  dateStyle: "medium",
  timeStyle: "short",
  timeZone: "Asia/Tokyo",
});

export function formatDateTime(date: Date) {
  return dateTime.format(date);
}

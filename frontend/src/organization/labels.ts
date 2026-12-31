import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

export const organizationTypeLabels: Record<OrganizationType, string> = {
  [OrganizationType.UNSPECIFIED]: "不明",
  [OrganizationType.COMMERCIAL]: "営利",
  [OrganizationType.NON_COMMERCIAL]: "非営利",
  [OrganizationType.ADMIN]: "実行委員",
  [OrganizationType.NO_BOOTH]: "出展なし",
};

/** 団体に選べる種類。実行委員会は年度と一緒に作るので、選べない */
export const organizationTypes = [
  OrganizationType.COMMERCIAL,
  OrganizationType.NON_COMMERCIAL,
  OrganizationType.NO_BOOTH,
];

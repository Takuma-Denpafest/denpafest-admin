import {
  type ListOrganizationsResponse_Item,
  OrganizationType,
} from "@/gen/denpafest/admin/v1/organization_pb";

/** 出展するはずの団体なのに、まだ出展がないか */
export function isMissingBooth({ organization, booth }: ListOrganizationsResponse_Item) {
  const type = organization?.type;
  return (
    !booth && (type === OrganizationType.COMMERCIAL || type === OrganizationType.NON_COMMERCIAL)
  );
}

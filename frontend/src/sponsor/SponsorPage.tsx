import { create } from "@bufbuild/protobuf";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useSession } from "@/auth/session";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { TextField } from "@/components/TextField";
import { ContentHeader } from "@/content/ContentHeader";
import { ContentView, sponsorFields } from "@/content/fields";
import { PublishForm } from "@/content/PublishForm";
import { usePublishEditor } from "@/content/usePublishEditor";
import {
  type GetSponsorResponse,
  type SponsorContent,
  SponsorContentSchema,
  SponsorService,
} from "@/gen/denpafest/admin/v1/sponsor_pb";
import { PhotoField } from "@/image/PhotoField";

type Props = { id: string; onDeleted: () => Promise<unknown> };

/** 1社の協賛企業の、編集か表示をする画面 */
export function SponsorPage({ id, onDeleted }: Props) {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(SponsorService.method.getSponsor, { id }, { gcTime: 0 });
  const remove = useMutation(SponsorService.method.deleteSponsor);
  const sponsor = query.data;
  if (!sponsor?.content) return <QueryStatus query={query} />;
  const { content, version } = sponsor;
  return (
    <>
      <ContentHeader
        id={id}
        name={content.name}
        status={content.status}
        liveState={sponsor.liveState}
        deletion={
          sponsor.canEdit
            ? { onDelete: () => remove.mutateAsync({ id, version }), onDeleted }
            : undefined
        }
      />
      {sponsor.canEdit ? (
        <Editor key={id} id={id} sponsor={sponsor} />
      ) : (
        <ContentView
          fields={sponsorFields.filter(({ key }) => key !== "name" && key !== "status")}
          content={content}
        />
      )}
    </>
  );
}

const toForm = (content: SponsorContent) => content;
const toContent = ({ $unknown: _, ...form }: SponsorContent) => create(SponsorContentSchema, form);

function Editor({ id, sponsor }: { id: string; sponsor: GetSponsorResponse }) {
  const { refetch } = useQuery(SponsorService.method.getSponsor, { id }, { enabled: false });
  const update = useMutation(SponsorService.method.updateSponsor);
  // 団体が持たないデータなので、写真は自分の実行委員会のものとして送る。
  const organizationId = useSession().data?.organization?.id ?? "";
  const editor = usePublishEditor({
    schema: SponsorContentSchema,
    initial: sponsor,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync({ id, ...value }),
  });
  const { form, change, errorOf } = editor;
  const line = { maxLength: 100, autoComplete: "off" };
  return (
    <PublishForm editor={editor} fields={sponsorFields}>
      <FormSection title="企業">
        <TextField
          {...line}
          id="name"
          label="企業名（必須）"
          required
          value={form.name}
          onChange={(name) => change({ name })}
          error={errorOf("name")}
        />
        <TextField
          {...line}
          id="name-en"
          label="英語の企業名"
          value={form.nameEn}
          onChange={(nameEn) => change({ nameEn })}
          error={errorOf("name_en")}
        />
        <TextField
          id="url"
          label="企業サイト"
          type="url"
          placeholder="https://"
          maxLength={2000}
          autoComplete="off"
          value={form.url}
          onChange={(url) => change({ url })}
          error={errorOf("url")}
        />
        <TextAreaField
          id="business"
          label="事業内容"
          value={form.business}
          onChange={(business) => change({ business })}
          error={errorOf("business")}
        />
        <PhotoField
          organizationId={organizationId}
          label="バナー"
          name="バナー"
          id={form.bannerImageId}
          onChange={(bannerImageId) => change({ bannerImageId })}
          error={errorOf("banner_image_id")}
        />
      </FormSection>
      <FormSection title="企業からのメッセージ">
        <TextField
          {...line}
          id="person-name"
          label="話し手の名前"
          value={form.personName}
          onChange={(personName) => change({ personName })}
          error={errorOf("person_name")}
        />
        <TextField
          {...line}
          id="person-role"
          label="話し手の肩書き"
          value={form.personRole}
          onChange={(personRole) => change({ personRole })}
          error={errorOf("person_role")}
        />
        <PhotoField
          organizationId={organizationId}
          label="話し手の写真"
          name="話し手の写真"
          id={form.personPhotoId}
          onChange={(personPhotoId) => change({ personPhotoId })}
          error={errorOf("person_photo_id")}
        />
        <TextField
          {...line}
          id="catch"
          label="見出しの一言"
          value={form.catch}
          onChange={(value) => change({ catch: value })}
          error={errorOf("catch")}
        />
        <TextAreaField
          id="origin"
          label="原体験"
          value={form.origin}
          onChange={(origin) => change({ origin })}
          error={errorOf("origin")}
        />
        <TextAreaField
          id="business-intro"
          label="事業紹介"
          value={form.businessIntro}
          onChange={(businessIntro) => change({ businessIntro })}
          error={errorOf("business_intro")}
        />
        <TextAreaField
          id="belief"
          label="大切にしていること"
          value={form.belief}
          onChange={(belief) => change({ belief })}
          error={errorOf("belief")}
        />
        <TextAreaField
          id="to-students"
          label="学生への一言"
          value={form.toStudents}
          onChange={(toStudents) => change({ toStudents })}
          error={errorOf("to_students")}
        />
      </FormSection>
    </PublishForm>
  );
}

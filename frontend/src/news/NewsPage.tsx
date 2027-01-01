import { create } from "@bufbuild/protobuf";
import { timestampDate } from "@bufbuild/protobuf/wkt";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { TextField } from "@/components/TextField";
import { Checkbox } from "@/components/ui/checkbox";
import { Field, FieldLabel } from "@/components/ui/field";
import { ContentHeader } from "@/content/ContentHeader";
import { formatDateTime } from "@/content/dates";
import { ContentView, newsFields } from "@/content/fields";
import { PublishForm } from "@/content/PublishForm";
import { usePublishEditor } from "@/content/usePublishEditor";
import {
  type GetNewsResponse,
  type NewsContent,
  NewsContentSchema,
  NewsService,
} from "@/gen/denpafest/admin/v1/news_pb";
import { PhotoList } from "@/image/PhotoList";

type Props = { id: string; onDeleted: () => Promise<unknown> };

/** 1件のお知らせの、編集か表示をする画面 */
export function NewsPage({ id, onDeleted }: Props) {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(NewsService.method.getNews, { id }, { gcTime: 0 });
  const remove = useMutation(NewsService.method.deleteNews);
  const news = query.data;
  if (!news?.content) return <QueryStatus query={query} />;
  const { content, version, createdAt, updatedAt } = news;
  return (
    <>
      <ContentHeader
        id={id}
        name={content.title}
        status={content.status}
        liveState={news.liveState}
        organization={{ id: content.organizationId, name: news.organizationName }}
        details={
          <>
            {createdAt && <span>作成 {formatDateTime(timestampDate(createdAt))}</span>}
            {updatedAt && <span>更新 {formatDateTime(timestampDate(updatedAt))}</span>}
          </>
        }
        deletion={
          news.canEdit
            ? {
                parts: "写真",
                onDelete: () => remove.mutateAsync({ id, version }),
                onDeleted,
              }
            : undefined
        }
      />
      {news.canEdit ? (
        <Editor key={id} id={id} news={news} />
      ) : (
        <ContentView
          fields={newsFields.filter(({ key }) => key !== "title" && key !== "status")}
          content={content}
        />
      )}
    </>
  );
}

const toForm = (content: NewsContent) => content;
const toContent = ({ $unknown: _, ...form }: NewsContent) => create(NewsContentSchema, form);

function Editor({ id, news }: { id: string; news: GetNewsResponse }) {
  const { refetch } = useQuery(NewsService.method.getNews, { id }, { enabled: false });
  const update = useMutation(NewsService.method.updateNews);
  const editor = usePublishEditor({
    schema: NewsContentSchema,
    initial: news,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync({ id, ...value }),
  });
  const { form, change, errorOf } = editor;
  return (
    <PublishForm editor={editor} fields={newsFields}>
      <FormSection title="内容">
        <TextField
          id="title"
          label="見出し"
          required
          maxLength={100}
          autoComplete="off"
          value={form.title}
          onChange={(title) => change({ title })}
          error={errorOf("title")}
        />
        <TextAreaField
          id="body"
          label="本文"
          className="min-h-32"
          value={form.body}
          onChange={(body) => change({ body })}
          error={errorOf("body")}
        />
        <Field orientation="horizontal" data-disabled={!news.canMarkImportant}>
          <Checkbox
            id="important"
            disabled={!news.canMarkImportant}
            checked={form.important}
            onCheckedChange={(important) => change({ important })}
          />
          <FieldLabel htmlFor="important">重要</FieldLabel>
        </Field>
      </FormSection>
      <FormSection title="写真">
        <PhotoList
          organizationId={form.organizationId}
          ids={form.imageIds}
          onChange={(update) => change(({ imageIds }) => ({ imageIds: update(imageIds) }))}
          error={errorOf("image_ids")}
        />
      </FormSection>
    </PublishForm>
  );
}

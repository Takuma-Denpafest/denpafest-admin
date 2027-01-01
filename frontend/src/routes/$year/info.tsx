import { create } from "@bufbuild/protobuf";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useSession } from "@/auth/session";
import { FormSection } from "@/components/FormSection";
import { PageHeader } from "@/components/PageHeader";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { TextField } from "@/components/TextField";
import { buttonVariants } from "@/components/ui/button";
import { EditorForm } from "@/content/EditorForm";
import { ContentView, festivalFields } from "@/content/fields";
import { useEditor } from "@/content/useEditor";
import {
  type FestivalContent,
  FestivalContentSchema,
  FestivalService,
  type GetFestivalResponse,
} from "@/gen/denpafest/admin/v1/festival_pb";

export const Route = createFileRoute("/$year/info")({ component: FestivalInfo });

function FestivalInfo() {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(FestivalService.method.getFestival, {}, { gcTime: 0 });
  const festival = query.data;
  return (
    <>
      <PageHeader title="基本情報">
        <Link
          from={Route.fullPath}
          to="/$year/audit"
          search={{ type: "festival" }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          変更履歴
        </Link>
      </PageHeader>
      {!festival?.content ? (
        <QueryStatus query={query} />
      ) : festival.canEdit ? (
        <Editor festival={festival} />
      ) : (
        <ContentView fields={festivalFields} content={festival.content} />
      )}
    </>
  );
}

/** 第何回かは、入力の途中で空にもなる。 */
type Form = Omit<FestivalContent, "$typeName" | "$unknown" | "edition"> & { edition: string };

const toForm = ({ edition, ...content }: FestivalContent): Form => ({
  ...content,
  edition: String(edition),
});

const toContent = (form: Form) =>
  create(FestivalContentSchema, { ...form, edition: Number(form.edition) });

function Editor({ festival }: { festival: GetFestivalResponse }) {
  const { refetch } = useQuery(FestivalService.method.getFestival, {}, { enabled: false });
  const update = useMutation(FestivalService.method.updateFestival);
  const year = useSession().data?.festival?.year;
  const editor = useEditor({
    schema: FestivalContentSchema,
    initial: festival,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync(value),
  });
  const { form, change, errorOf } = editor;
  return (
    <EditorForm editor={editor} fields={festivalFields}>
      <FormSection title="電波祭">
        <div className="flex flex-wrap items-start gap-3">
          <div className="w-32">
            <TextField id="year" label="開催年" disabled value={String(year ?? "")} />
          </div>
          <div className="w-32">
            <TextField
              id="edition"
              label="第何回"
              type="number"
              required
              min={1}
              max={999}
              value={form.edition}
              onChange={(edition) => change({ edition })}
              error={errorOf("edition")}
            />
          </div>
        </div>
        <TextField
          id="name"
          label="名称"
          required
          maxLength={100}
          autoComplete="off"
          value={form.name}
          onChange={(name) => change({ name })}
          error={errorOf("name")}
        />
      </FormSection>
      <FormSection title="テーマ">
        <TextField
          id="theme"
          label="テーマ（任意）"
          maxLength={100}
          autoComplete="off"
          value={form.theme}
          onChange={(theme) => change({ theme })}
          error={errorOf("theme")}
        />
        <TextAreaField
          id="theme-description"
          label="テーマの説明（任意）"
          value={form.themeDescription}
          onChange={(themeDescription) => change({ themeDescription })}
          error={errorOf("theme_description")}
        />
      </FormSection>
      <FormSection title="挨拶">
        <TextAreaField
          id="greeting-student"
          label="学生代表の挨拶（任意）"
          className="min-h-40"
          value={form.greetingStudent}
          onChange={(greetingStudent) => change({ greetingStudent })}
          error={errorOf("greeting_student")}
        />
        <TextAreaField
          id="greeting-principal"
          label="校長の挨拶（任意）"
          className="min-h-40"
          value={form.greetingPrincipal}
          onChange={(greetingPrincipal) => change({ greetingPrincipal })}
          error={errorOf("greeting_principal")}
        />
      </FormSection>
    </EditorForm>
  );
}

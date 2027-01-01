import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { type FormEvent, useCallback, useEffect } from "react";
import { BackLink } from "@/components/BackLink";
import { ConfirmButton } from "@/components/ConfirmButton";
import { FormSection } from "@/components/FormSection";
import { PageHeader } from "@/components/PageHeader";
import { QueryStatus } from "@/components/QueryStatus";
import { TextField } from "@/components/TextField";
import { buttonVariants } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { formatDay } from "@/content/dates";
import { EditorForm } from "@/content/EditorForm";
import { ContentView, festivalDayFields } from "@/content/fields";
import { useEditor } from "@/content/useEditor";
import { toContent, toForm } from "@/day/form";
import { KaraokeNotice } from "@/day/KaraokeNotice";
import { ReviewSection } from "@/day/ReviewSection";
import { TimetableRows } from "@/day/TimetableRows";
import { useReview } from "@/day/useReview";
import { ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";
import {
  FestivalDayContentSchema,
  FestivalDayService,
  type GetFestivalDayResponse,
} from "@/gen/denpafest/admin/v1/festival_day_pb";

export const Route = createFileRoute("/$year/days/$id")({
  validateSearch: (search): { tab?: "timetable" } =>
    search.tab === "timetable" ? { tab: "timetable" } : {},
  component: DayDetail,
});

type Tab = "time" | "timetable";

function DayDetail() {
  const { id } = Route.useParams();
  // 編集は必ず最新の内容から始める。
  const query = useQuery(FestivalDayService.method.getFestivalDay, { id }, { gcTime: 0 });
  const day = query.data;
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/days">
        開催日の一覧に戻る
      </BackLink>
      {day?.content ? <DayPage key={id} day={day} /> : <QueryStatus query={query} />}
    </>
  );
}

function DayPage({ day }: { day: GetFestivalDayResponse }) {
  const { id } = Route.useParams();
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  const remove = useMutation(FestivalDayService.method.deleteFestivalDay);
  const { content, version, canEdit } = day;
  if (!content) return null;
  const name = formatDay(content.date);
  return (
    <>
      <PageHeader title={name}>
        <Link
          from={Route.fullPath}
          to="/$year/audit"
          search={{ entity: id }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          変更履歴
        </Link>
        {canEdit && (
          <ConfirmButton
            title={`${name}を開催日から削除しますか？`}
            description="タイムテーブルも一緒に削除します。監査ログから元に戻せます。"
            action="削除"
            onConfirm={async () => {
              await remove.mutateAsync({ id, version });
              await navigate({ to: "/$year/days", ignoreBlocker: true });
              await client.invalidateQueries();
            }}
          >
            削除
          </ConfirmButton>
        )}
      </PageHeader>
      {canEdit ? (
        <Editor day={day} />
      ) : (
        <ContentView fields={festivalDayFields} content={content} />
      )}
    </>
  );
}

function Editor({ day }: { day: GetFestivalDayResponse }) {
  const { id, year } = Route.useParams();
  const { tab = "time" } = Route.useSearch();
  const navigate = Route.useNavigate();
  const { refetch } = useQuery(
    FestivalDayService.method.getFestivalDay,
    { id },
    { enabled: false },
  );
  const update = useMutation(FestivalDayService.method.updateFestivalDay);
  const editor = useEditor({
    schema: FestivalDayContentSchema,
    initial: day,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync({ id, ...value, ...review.sessions() }),
    // 日時が変われば、直す時刻の一覧も変わる。
    confirmResolved: true,
  });
  const { form, opened, change, error, errorOf } = editor;
  const review = useReview({ day, saved: opened, next: form });

  // 確認している間に出展や企画が変わったら、一覧を新しくして、もう一度確かめてもらう。
  const stale = error?.reason === ErrorReason.SESSIONS_CHANGED;
  useEffect(() => {
    if (stale) refetch();
  }, [stale, refetch]);

  const openTab = useCallback(
    (tab: Tab) =>
      navigate({
        search: tab === "timetable" ? { tab } : {},
        replace: true,
        resetScroll: false,
      }),
    [navigate],
  );
  // 直すところが隠れたままにならないように、そのタブを開く。
  const failed = error?.field;
  useEffect(() => {
    if (failed) openTab(failed.startsWith("timetable") ? "timetable" : "time");
  }, [failed, openTab]);
  const revealInvalid = (owner: Tab) => async (event: FormEvent) => {
    if (owner === tab) return;
    // 隠れた入力欄には、ブラウザーが誤りを表示できない。
    event.preventDefault();
    const input = event.target as HTMLInputElement;
    if (input.form?.querySelector(":invalid") !== input) return;
    await openTab(owner);
    requestAnimationFrame(() => input.reportValidity());
  };

  return (
    <EditorForm editor={editor} fields={festivalDayFields}>
      <Tabs value={tab} onValueChange={openTab}>
        <TabsList>
          <TabsTrigger value="time">日時</TabsTrigger>
          <TabsTrigger value="timetable">タイムテーブル</TabsTrigger>
        </TabsList>
        <TabsContent value="time" keepMounted onInvalidCapture={revealInvalid("time")}>
          <FormSection>
            <div className="flex flex-wrap items-start gap-3">
              <div className="w-44">
                <TextField
                  id="date"
                  label="日付"
                  type="date"
                  required
                  min={`${year}-01-01`}
                  max={`${year}-12-31`}
                  value={form.date}
                  onChange={(date) => change({ date })}
                  error={errorOf("date")}
                />
              </div>
              <div className="w-32">
                <TextField
                  id="opens-at"
                  label="開場"
                  type="time"
                  required
                  value={form.opensAt}
                  onChange={(opensAt) => change({ opensAt })}
                  error={errorOf("opens_at")}
                />
              </div>
              <div className="w-32">
                <TextField
                  id="closes-at"
                  label="閉場"
                  type="time"
                  required
                  value={form.closesAt}
                  onChange={(closesAt) => change({ closesAt })}
                  error={errorOf("closes_at")}
                />
              </div>
            </div>
            <KaraokeNotice from={opened.content.date} to={form.date} />
          </FormSection>
          <ReviewSection review={review} from={opened.content.date} next={form} />
        </TabsContent>
        <TabsContent value="timetable" keepMounted onInvalidCapture={revealInvalid("timetable")}>
          <FormSection>
            <TimetableRows
              rows={form.timetable}
              onChange={(timetable) => change({ timetable })}
              error={error}
            />
          </FormSection>
        </TabsContent>
      </Tabs>
    </EditorForm>
  );
}

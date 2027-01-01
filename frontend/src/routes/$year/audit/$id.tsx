import { type DescMessage, equals, type MessageShape } from "@bufbuild/protobuf";
import { timestampDate } from "@bufbuild/protobuf/wkt";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, useCanGoBack, useRouter } from "@tanstack/react-router";
import { describeLog } from "@/audit/labels";
import { BackLink } from "@/components/BackLink";
import { ConfirmButton } from "@/components/ConfirmButton";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDateTime } from "@/content/dates";
import { FieldValue } from "@/content/FieldValue";
import {
  type ContentField,
  festivalDayFields,
  festivalFields,
  imageTotalFields,
  locationFields,
  newsFields,
  organizationFields,
  sponsorFields,
  syncSettingsFields,
  useBoothFields,
  useBusFields,
  useEventFields,
  useKaraokeFields,
} from "@/content/fields";
import { changedFields } from "@/content/merge";
import {
  AuditService,
  type Content,
  ContentSchema,
  EntityType,
  type GetAuditLogResponse,
} from "@/gen/denpafest/admin/v1/audit_pb";
import { BoothContentSchema } from "@/gen/denpafest/admin/v1/booth_pb";
import { BusContentSchema } from "@/gen/denpafest/admin/v1/bus_pb";
import { EventContentSchema } from "@/gen/denpafest/admin/v1/event_pb";
import { FestivalDayContentSchema } from "@/gen/denpafest/admin/v1/festival_day_pb";
import { FestivalContentSchema } from "@/gen/denpafest/admin/v1/festival_pb";
import { KaraokeContentSchema } from "@/gen/denpafest/admin/v1/karaoke_pb";
import { LocationContentSchema } from "@/gen/denpafest/admin/v1/location_pb";
import { NewsContentSchema } from "@/gen/denpafest/admin/v1/news_pb";
import { OrganizationContentSchema } from "@/gen/denpafest/admin/v1/organization_pb";
import { SponsorContentSchema } from "@/gen/denpafest/admin/v1/sponsor_pb";
import { ImageTotalSchema } from "@/gen/denpafest/admin/v1/storage_pb";
import { SyncSettingsSchema } from "@/gen/denpafest/admin/v1/sync_pb";

export const Route = createFileRoute("/$year/audit/$id")({ component: AuditLogDetail });

function AuditLogDetail() {
  const { id } = Route.useParams();
  const router = useRouter();
  const canGoBack = useCanGoBack();
  const result = useQuery(AuditService.method.getAuditLog, { id });
  const detail = result.data;
  const log = detail?.log;
  return (
    <>
      <BackLink
        from={Route.fullPath}
        to="/$year/audit"
        onClick={(event) => {
          // 一覧から来たときは、絞り込みを残したまま戻る。
          if (!canGoBack) return;
          event.preventDefault();
          router.history.back();
        }}
      >
        戻る
      </BackLink>
      <QueryStatus query={result} />
      {log && (
        <>
          <PageTitle>{describeLog(log)}</PageTitle>
          <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-2">
            <dt className="text-muted-foreground">日時</dt>
            <dd className="tabular-nums">
              {log.occurredAt && formatDateTime(timestampDate(log.occurredAt))}
            </dd>
            <dt className="text-muted-foreground">操作した団体</dt>
            <dd>{log.organizationName || "サーバー"}</dd>
          </dl>
          <Changes before={detail.before} after={detail.after} />
          {detail.restored && <Restore detail={detail} />}
        </>
      )}
    </>
  );
}

type ChangesProps = {
  before?: Content;
  after?: Content;
  labels?: [string, string];
  /** 変わる項目がないときに代わりに出すもの */
  fallback?: string;
};

/** 種類ごとに、項目の見せ方を選ぶ。 */
function Changes(props: ChangesProps) {
  const boothFields = useBoothFields();
  const eventFields = useEventFields();
  const karaokeFields = useKaraokeFields();
  const busFields = useBusFields();
  const [before, after] = [props.before?.kind, props.after?.kind];
  const pick = <Case extends NonNullable<Content["kind"]["case"]>>(name: Case) => {
    type Value = Extract<Content["kind"], { case: Case }>["value"];
    return {
      before: before?.case === name ? (before.value as Value) : undefined,
      after: after?.case === name ? (after.value as Value) : undefined,
      labels: props.labels,
    };
  };
  switch (before?.case ?? after?.case) {
    case "booth":
      return <Diff schema={BoothContentSchema} fields={boothFields} {...pick("booth")} />;
    case "event":
      return <Diff schema={EventContentSchema} fields={eventFields} {...pick("event")} />;
    case "news":
      return <Diff schema={NewsContentSchema} fields={newsFields} {...pick("news")} />;
    case "sponsor":
      return <Diff schema={SponsorContentSchema} fields={sponsorFields} {...pick("sponsor")} />;
    case "karaoke":
      return <Diff schema={KaraokeContentSchema} fields={karaokeFields} {...pick("karaoke")} />;
    case "bus":
      return <Diff schema={BusContentSchema} fields={busFields} {...pick("bus")} />;
    case "organization":
      return (
        <Diff
          schema={OrganizationContentSchema}
          fields={organizationFields}
          {...pick("organization")}
        />
      );
    case "location":
      return <Diff schema={LocationContentSchema} fields={locationFields} {...pick("location")} />;
    case "festivalDay":
      return (
        <Diff
          schema={FestivalDayContentSchema}
          fields={festivalDayFields}
          {...pick("festivalDay")}
        />
      );
    case "festival":
      return <Diff schema={FestivalContentSchema} fields={festivalFields} {...pick("festival")} />;
    case "sync":
      return <Diff schema={SyncSettingsSchema} fields={syncSettingsFields} {...pick("sync")} />;
    case "images":
      return <Diff schema={ImageTotalSchema} fields={imageTotalFields} {...pick("images")} />;
    default:
      return null;
  }
}

type DiffProps<Desc extends DescMessage> = {
  schema: Desc;
  fields: ContentField<MessageShape<Desc>>[];
  before?: MessageShape<Desc>;
  after?: MessageShape<Desc>;
  labels?: [string, string];
};

/** 変わった項目だけを並べる。追加と削除では、片方だけを出す。 */
function Diff<Desc extends DescMessage>(props: DiffProps<Desc>) {
  const { schema, fields, before, after, labels = ["変更前", "変更後"] } = props;
  const changed = before && after ? changedFields(schema, before, after) : undefined;
  const sides = [
    {
      label: labels[0],
      content: before,
      compare: after && ({ to: after, tone: "removed" } as const),
    },
    {
      label: labels[1],
      content: after,
      compare: before && ({ to: before, tone: "added" } as const),
    },
  ].filter(({ content }) => content);
  return (
    <Panel>
      <Table className="table-fixed">
        <TableHeader>
          <TableRow>
            <TableHead className="w-28 @max-md:w-24">項目</TableHead>
            {sides.map(({ label }) => (
              <TableHead key={label}>{sides.length === 1 ? "内容" : label}</TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {fields
            .filter(({ key }) => !changed || changed.includes(key))
            .map((field) => (
              <TableRow key={field.key} className="align-top">
                <TableCell className="align-top text-muted-foreground">{field.label}</TableCell>
                {sides.map(({ label, content, compare }) => (
                  <TableCell key={label} className="align-top whitespace-normal">
                    <FieldValue field={field} content={content} compare={compare} />
                  </TableCell>
                ))}
              </TableRow>
            ))}
        </TableBody>
      </Table>
    </Panel>
  );
}

/** 今の内容との差を見せてから、この変更の前に戻す。 */
function Restore({ detail }: { detail: GetAuditLogResponse }) {
  const { log, before, restored, current, currentVersion } = detail;
  const client = useQueryClient();
  const restore = useMutation(AuditService.method.restore, {
    onSettled: () => client.invalidateQueries(),
  });
  if (!log || !restored) return null;

  // 消えた写真や、団体が変えられない項目は、変更の前と同じにならない。
  const isSame = !!before && equals(ContentSchema, restored, before);

  if (current && equals(ContentSchema, restored, current)) {
    return (
      <p className="text-muted-foreground">
        {isSame
          ? "今の内容は、この変更の前と同じです。"
          : "この変更で、元に戻せるものはありません。"}
      </p>
    );
  }
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-lg font-semibold">この変更の前に戻す</h2>
      {current ? (
        <Changes before={current} after={restored} labels={["今の内容", "戻した後"]} />
      ) : (
        <>
          <p>
            今は削除されています。戻すと、{isSame ? "上" : "次"}の内容になります。
            {log.entityType === EntityType.ORGANIZATION && "パスワードは新しく発行します。"}
          </p>
          {!isSame && <Changes after={restored} />}
        </>
      )}
      <div>
        <ConfirmButton
          title={`「${log.entityName}」を元に戻しますか？`}
          description={
            current
              ? "この変更より後に加えた変更も、上の表のとおりに戻ります。"
              : "上の内容で元に戻します。"
          }
          action="元に戻す"
          onConfirm={() => restore.mutateAsync({ auditLogId: log.id, currentVersion })}
        >
          元に戻す
        </ConfirmButton>
      </div>
    </section>
  );
}

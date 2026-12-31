CREATE TYPE "publish_failure" AS ENUM ('no_festival_days', 'invalid_document', 'destination_failed', 'destination_denied', 'bucket_not_found', 'interrupted');
ALTER TYPE "entity_type" ADD VALUE 'sync';
CREATE TYPE "publication_status" AS ENUM ('running', 'succeeded', 'failed');
ALTER TYPE "audit_action" ADD VALUE 'publish';
ALTER TYPE "audit_action" ADD VALUE 'close';
CREATE TABLE "publications" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "organization_id" UUID,
    "organization_name" TEXT,
    "status" "publication_status" NOT NULL,
    "endpoint" TEXT NOT NULL,
    "bucket" TEXT NOT NULL,
    "documents" JSONB NOT NULL,
    "failure" "publish_failure",
    "failure_detail" TEXT,
    "started_at" TIMESTAMPTZ(6) NOT NULL,
    "finished_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);
CREATE INDEX "index_publications_by_festival_id" ON "publications" ("festival_id");
CREATE TABLE "sync_settings" (
    "id" UUID NOT NULL,
    "interval_seconds" INTEGER NOT NULL,
    "endpoint" TEXT,
    "bucket" TEXT,
    "access_key_id" TEXT,
    "secret_encrypted" BYTEA,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
-- 設定はこの1行だけを使う（SyncSettings::ID）。初めの間隔は5分
INSERT INTO "sync_settings" ("id", "interval_seconds", "updated_at", "version")
VALUES ('00000000-0000-0000-0000-000000000001', 300, now(), 1);

CREATE TYPE "entity_type" AS ENUM ('festival', 'festival_day', 'organization', 'location', 'booth');
CREATE TYPE "publish_status" AS ENUM ('draft', 'published');
CREATE TYPE "audit_action" AS ENUM ('create', 'edit', 'delete', 'restore', 'reorder', 'login', 'view_password', 'reissue_password');
-- すでにある年度にも値を入れてから、既定値を外す。
ALTER TABLE "festivals" ADD COLUMN "changed_at" TIMESTAMPTZ(6) NOT NULL DEFAULT now();
ALTER TABLE "festivals" ALTER COLUMN "changed_at" DROP DEFAULT;
CREATE TABLE "booth_sessions" (
    "id" UUID NOT NULL,
    "booth_id" UUID NOT NULL,
    "festival_day_id" UUID NOT NULL,
    "starts_at" TIME(6) NOT NULL,
    "ends_at" TIME(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_booth_sessions_by_booth_id" ON "booth_sessions" ("booth_id");
CREATE INDEX "index_booth_sessions_by_festival_day_id" ON "booth_sessions" ("festival_day_id");
CREATE TABLE "locations" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "position" INTEGER NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_locations_by_festival_id" ON "locations" ("festival_id");
CREATE TABLE "menu_items" (
    "id" UUID NOT NULL,
    "booth_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "price" INTEGER NOT NULL,
    "description" TEXT,
    "position" INTEGER NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_menu_items_by_booth_id" ON "menu_items" ("booth_id");
CREATE TABLE "booths" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "location_id" UUID,
    "name" TEXT NOT NULL,
    "description" TEXT,
    "status" "publish_status" NOT NULL,
    "position" INTEGER NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_booths_by_organization_id" ON "booths" ("organization_id");
CREATE INDEX "index_booths_by_location_id" ON "booths" ("location_id");
CREATE TABLE "audit_logs" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "organization_id" UUID,
    "organization_name" TEXT,
    "request_id" TEXT,
    "occurred_at" TIMESTAMPTZ(6) NOT NULL,
    "action" "audit_action" NOT NULL,
    "entity_type" "entity_type" NOT NULL,
    "entity_id" UUID NOT NULL,
    "entity_name" TEXT,
    "before" JSONB,
    "after" JSONB,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_audit_logs_by_festival_id" ON "audit_logs" ("festival_id");
CREATE INDEX "index_audit_logs_by_entity_id" ON "audit_logs" ("entity_id");
CREATE TABLE "festival_days" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "date" DATE NOT NULL,
    "opens_at" TIME(6) NOT NULL,
    "closes_at" TIME(6) NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_festival_days_by_festival_id" ON "festival_days" ("festival_id");

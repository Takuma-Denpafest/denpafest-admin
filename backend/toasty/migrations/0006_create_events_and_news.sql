ALTER TYPE "entity_type" ADD VALUE 'event';
ALTER TYPE "entity_type" ADD VALUE 'news';
CREATE TABLE "event_images" (
    "id" UUID NOT NULL,
    "event_id" UUID NOT NULL,
    "image_id" UUID NOT NULL,
    "position" INTEGER NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_event_images_by_event_id" ON "event_images" ("event_id");
CREATE TABLE "news" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "title" TEXT NOT NULL,
    "body" TEXT,
    "important" BOOLEAN NOT NULL,
    "status" "publish_status" NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_news_by_organization_id" ON "news" ("organization_id");
CREATE TABLE "events" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "location_id" UUID,
    "title" TEXT NOT NULL,
    "description" TEXT,
    "status" "publish_status" NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_events_by_organization_id" ON "events" ("organization_id");
CREATE INDEX "index_events_by_location_id" ON "events" ("location_id");
CREATE TABLE "event_sessions" (
    "id" UUID NOT NULL,
    "event_id" UUID NOT NULL,
    "festival_day_id" UUID NOT NULL,
    "starts_at" TIME(6) NOT NULL,
    "ends_at" TIME(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_event_sessions_by_event_id" ON "event_sessions" ("event_id");
CREATE INDEX "index_event_sessions_by_festival_day_id" ON "event_sessions" ("festival_day_id");
CREATE TABLE "news_images" (
    "id" UUID NOT NULL,
    "news_id" UUID NOT NULL,
    "image_id" UUID NOT NULL,
    "position" INTEGER NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_news_images_by_news_id" ON "news_images" ("news_id");

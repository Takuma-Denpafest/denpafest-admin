CREATE TYPE "bus_direction" AS ENUM ('outbound', 'inbound');
ALTER TYPE "entity_type" ADD VALUE 'sponsor';
ALTER TYPE "entity_type" ADD VALUE 'karaoke';
ALTER TYPE "entity_type" ADD VALUE 'bus';
CREATE TABLE "bus_trips" (
    "id" UUID NOT NULL,
    "bus_route_id" UUID NOT NULL,
    "festival_day_id" UUID NOT NULL,
    "direction" "bus_direction" NOT NULL,
    "times" TIME(6)[] NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_bus_trips_by_bus_route_id" ON "bus_trips" ("bus_route_id");
CREATE INDEX "index_bus_trips_by_festival_day_id" ON "bus_trips" ("festival_day_id");
CREATE TABLE "bus_routes" (
    "id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "outbound_stops" TEXT[] NOT NULL,
    "inbound_stops" TEXT[] NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE TABLE "sponsors" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "name_en" TEXT,
    "url" TEXT,
    "business" TEXT,
    "banner_image_id" UUID,
    "person_name" TEXT,
    "person_role" TEXT,
    "person_photo_id" UUID,
    "catch" TEXT,
    "origin" TEXT,
    "business_intro" TEXT,
    "belief" TEXT,
    "to_students" TEXT,
    "status" "publish_status" NOT NULL,
    "position" INTEGER NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_sponsors_by_festival_id" ON "sponsors" ("festival_id");
CREATE TABLE "karaokes" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "location_id" UUID,
    "title" TEXT NOT NULL,
    "description" TEXT,
    "date" DATE NOT NULL,
    "starts_at" TIME(6) NOT NULL,
    "ends_at" TIME(6) NOT NULL,
    "changeover_seconds" INTEGER NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_karaokes_by_organization_id" ON "karaokes" ("organization_id");
CREATE INDEX "index_karaokes_by_location_id" ON "karaokes" ("location_id");
CREATE TABLE "karaoke_entries" (
    "id" UUID NOT NULL,
    "karaoke_id" UUID NOT NULL,
    "position" INTEGER NOT NULL,
    "duration_seconds" INTEGER NOT NULL,
    "title" TEXT,
    "artist" TEXT,
    "singers" TEXT[] NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_karaoke_entries_by_karaoke_id" ON "karaoke_entries" ("karaoke_id");

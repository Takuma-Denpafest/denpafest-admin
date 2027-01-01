-- すでにある年度の版番号は1から始める。
ALTER TABLE "festivals" ADD COLUMN "info_version" BIGINT NOT NULL DEFAULT 1;
ALTER TABLE "festivals" ALTER COLUMN "info_version" DROP DEFAULT;
CREATE TABLE "timetable_items" (
    "id" UUID NOT NULL,
    "festival_day_id" UUID NOT NULL,
    "starts_at" TIME(6) NOT NULL,
    "label" TEXT NOT NULL,
    "color" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_timetable_items_by_festival_day_id" ON "timetable_items" ("festival_day_id");

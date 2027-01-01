ALTER TYPE "entity_type" ADD VALUE 'image';
ALTER TABLE "images" ADD COLUMN "removed_at" TIMESTAMPTZ(6);

-- これまでに外した写真は、外した日時が分からない。今日外したものとして数え始める。
UPDATE "images" SET "removed_at" = now() WHERE "used";

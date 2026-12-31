ALTER TYPE "publish_failure" ADD VALUE 'image_unavailable';
ALTER TABLE "menu_items" ADD COLUMN "image_id" UUID;
CREATE TABLE "booth_images" (
    "id" UUID NOT NULL,
    "booth_id" UUID NOT NULL,
    "image_id" UUID NOT NULL,
    "position" INTEGER NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_booth_images_by_booth_id" ON "booth_images" ("booth_id");
CREATE TABLE "images" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "width" INTEGER NOT NULL,
    "height" INTEGER NOT NULL,
    "size" INTEGER NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "used" BOOLEAN NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_images_by_organization_id" ON "images" ("organization_id");

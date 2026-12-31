CREATE TYPE "festival_status" AS ENUM ('preparing', 'published', 'closed');
CREATE TABLE "festivals" (
    "id" UUID NOT NULL,
    "year" INTEGER NOT NULL,
    "edition" INTEGER NOT NULL,
    "name" TEXT NOT NULL,
    "theme" TEXT,
    "theme_description" TEXT,
    "greeting_student" TEXT,
    "greeting_principal" TEXT,
    "status" "festival_status" NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_festivals_by_year" ON "festivals" ("year");

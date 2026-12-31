DROP INDEX "index_booths_by_organization_id";
CREATE UNIQUE INDEX "index_booths_by_organization_id" ON "booths" ("organization_id");

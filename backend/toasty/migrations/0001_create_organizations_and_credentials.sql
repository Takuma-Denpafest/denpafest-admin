CREATE TYPE "organization_type" AS ENUM ('commercial', 'non_commercial', 'admin', 'no_booth');
CREATE TABLE "credentials" (
    "id" UUID NOT NULL,
    "organization_id" UUID NOT NULL,
    "password_hmac" BYTEA NOT NULL,
    "password_encrypted" BYTEA NOT NULL,
    "issued_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_credentials_by_organization_id" ON "credentials" ("organization_id");
CREATE UNIQUE INDEX "index_credentials_by_password_hmac" ON "credentials" ("password_hmac");
CREATE TABLE "login_sessions" (
    "id" UUID NOT NULL,
    "credential_id" UUID NOT NULL,
    "password_issued_at" TIMESTAMPTZ(6) NOT NULL,
    "token_hash" BYTEA NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_login_sessions_by_credential_id" ON "login_sessions" ("credential_id");
CREATE UNIQUE INDEX "index_login_sessions_by_token_hash" ON "login_sessions" ("token_hash");
CREATE INDEX "index_login_sessions_by_expires_at" ON "login_sessions" ("expires_at");
CREATE TABLE "organizations" (
    "id" UUID NOT NULL,
    "festival_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "org_type" "organization_type" NOT NULL,
    "version" BIGINT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_organizations_by_festival_id" ON "organizations" ("festival_id");

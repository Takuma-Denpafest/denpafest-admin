# syntax=docker/dockerfile:1
# リポジトリの直下で: docker build -f deploy/Dockerfile .
# 版は mise.toml と合わせる。

FROM node:26.15.1-trixie-slim AS web
WORKDIR /app
RUN npm install -g pnpm@12.31.0 @bufbuild/buf@1.76.0
COPY frontend/package.json frontend/pnpm-lock.yaml frontend/
RUN cd frontend && pnpm install --frozen-lockfile
COPY buf.gen.yaml ./
COPY proto proto
COPY frontend frontend
RUN buf generate && cd frontend && pnpm run build

FROM rust:1.101.0-slim-trixie AS server
WORKDIR /app
COPY --from=bufbuild/buf:1.76.0 /usr/local/bin/buf /usr/local/bin/buf
# 依存だけを先にビルドする。Cargo.toml と Cargo.lock が変わらなければ、この層を使い回せる。
COPY Cargo.toml Cargo.lock ./
COPY backend/Cargo.toml backend/
RUN mkdir backend/src \
    && echo 'fn main() {}' | tee backend/build.rs backend/src/main.rs > backend/src/lib.rs \
    && cargo build --release --locked \
    && rm -r backend/build.rs backend/src
COPY proto proto
COPY schema schema
COPY backend backend
# Cargoは更新時刻で変更を見分ける。上の仮のファイルより新しくして、必ずビルドし直す。
RUN find backend -name '*.rs' -exec touch {} + && cargo build --release --locked

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=server /app/target/release/denpafest-admin /usr/local/bin/denpafest-admin
COPY --from=web /app/frontend/dist /srv/web
# コンテナの外（KubernetesのService）から届くように、コンテナ内の全アドレスで待ち受ける。
ENV LISTEN_ADDR=0.0.0.0:8080 STATIC_DIR=/srv/web
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/denpafest-admin"]

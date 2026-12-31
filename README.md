# denpafest-admin

電波祭のデータを編集し、公開用のJSONと画像を出力する管理アプリ。

## 始め方

[mise](https://mise.jdx.dev/) と Docker を入れてから、次を実行する。

```sh
mise trust
mise install
mise run dev
```

画面は http://localhost:5173 で開く。開発中は画面もサーバーも 0.0.0.0 で待ち受けるので、同じLANの端末からも `http://<このPCのIPアドレス>:5173` で開ける。サーバー（8080番）へのAPIは画面側が中継する。

## コマンド

| コマンド | 内容 |
| --- | --- |
| `mise run dev` | 開発用DB、サーバー、画面をまとめて起動 |
| `mise run gen` | protoからTypeScriptのコードを生成（Rustはビルド時に自動で生成） |
| `mise run db:generate` | モデルの変更からマイグレーションを作成 |
| `mise run db:migrate` | マイグレーションを適用（サーバーの起動時にも適用される） |
| `mise run check` | 整形、静的検査、テスト。CIと同じ |
| `mise run fmt` | コードを整形 |
| `mise run build` | 本番用にビルド |

## コミットとログ

- コミットメッセージは [Conventional Commits](https://www.conventionalcommits.org/ja/v1.0.0/) に従い、説明は日本語で書く。例: `feat(backend): 団体の登録を追加`
- ログに出すメッセージは英語で書く。

## 構成

```
proto/      APIの定義（画面とサーバーで共有）
schema/     公開JSONのJSON Schema
backend/    サーバー（Rust、Axum、ConnectRPC、Toasty）
frontend/   画面（React、Vite）
deploy/     コンテナと開発用DB
```

## 設定

| 環境変数 | 内容 |
| --- | --- |
| `DATABASE_URL` | PostgreSQLの接続先。必須 |
| `LISTEN_ADDR` | 待ち受けるアドレス。既定は `127.0.0.1:8080`。`mise run dev` とコンテナでは `0.0.0.0:8080` |
| `STATIC_DIR` | ビルドした画面の場所。指定するとサーバーが画面も配信する |
| `RUST_LOG` | ログの細かさ。既定は `info` |

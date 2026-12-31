# denpafest-admin

電波祭のデータを編集し、公開用のJSONと画像を出力する管理アプリ。

## 始め方

[mise](https://mise.jdx.dev/) と Docker を入れてから、次を実行する。

```sh
mise trust
mise install
mise run db:seed  # 初回だけ。実行委員のパスワードを表示する
mise run dev
```

画面は http://localhost:5173 で開く。開発中は画面もサーバーも 0.0.0.0 で待ち受けるので、同じLANの端末からも `http://<このPCのIPアドレス>:5173` で開ける。サーバー（8080番）へのAPIは画面側が中継する。

## コマンド

| コマンド | 内容 |
| --- | --- |
| `mise run dev` | 開発用のDBと写真の保存先、サーバー、画面をまとめて起動 |
| `mise run gen` | protoからTypeScriptのコードを生成（Rustはビルド時に自動で生成） |
| `mise run db:seed` | 開発用の年度を作り、実行委員のパスワードを表示 |
| `mise run db:generate` | モデルの変更からマイグレーションを作成 |
| `mise run db:migrate` | マイグレーションを適用（サーバーの起動時にも適用される） |
| `mise run storage:up` | 写真の保存先を起動（`mise run dev` でも起動する） |
| `mise run check` | 整形、静的検査、テスト。CIと同じ |
| `mise run fmt` | コードを整形 |
| `mise run build` | 本番用にビルド |

## 同期を手元で試す

`mise run dev` で起動する写真の保存先（RustFS）を、R2の代わりにも使える。「年度」の画面で年度を公開し、「同期」の画面で同期先を次のように設定する。

| 項目 | 値 |
| --- | --- |
| エンドポイント | `http://127.0.0.1:9000` |
| バケット | `dev` |
| アクセスキーID | `denpafest` |
| シークレットアクセスキー | `denpafest-development` |

本物のR2で試すときは、公開用とは別のバケットと、そのバケットだけを読み書きできる鍵を使う。

## 構成

```
proto/      APIの定義（画面とサーバーで共有）
schema/     公開JSONのJSON Schema
backend/    サーバー（Rust、Axum、ConnectRPC、Toasty）
frontend/   画面（React、Vite）
deploy/     コンテナと、開発用のDBと写真の保存先
```

## 設定

| 環境変数 | 内容 |
| --- | --- |
| `DATABASE_URL` | PostgreSQLの接続先。必須 |
| `SECRET_KEY` | パスワードと同期先の鍵を守る鍵。必須。`openssl rand -base64 32` で作る。変えると、発行済みのパスワードがすべて使えなくなり、同期先の鍵も入れ直しになる |
| `IMAGE_ENDPOINT` | 写真を保存するS3互換のストレージ（RustFS）のURL。必須 |
| `IMAGE_BUCKET` | 写真を保存するバケット。必須。先に作っておく |
| `IMAGE_ACCESS_KEY_ID` | 写真を保存するストレージのアクセスキーID。必須 |
| `IMAGE_SECRET_ACCESS_KEY` | 写真を保存するストレージのシークレットアクセスキー。必須 |
| `LISTEN_ADDR` | 待ち受けるアドレス。既定は `127.0.0.1:8080`。`mise run dev` とコンテナでは `0.0.0.0:8080` |
| `STATIC_DIR` | ビルドした画面の場所。指定するとサーバーが画面も配信する |
| `TRUST_FORWARDED_FOR` | `true` にすると、接続元を `X-Forwarded-For` から読む。必ずリバースプロキシを通る場合だけ使う |
| `RUST_LOG` | ログの細かさ。既定は `info` |

## 年度と実行委員

最初の年度と実行委員会だけは、コマンドで作る。表示されたパスワードでログインし、次の年度と団体は画面から作る。

```sh
denpafest-admin create-festival --year 2027 --edition 30 --name 第30回電波祭
denpafest-admin admin-password  # 実行委員のパスワードをもう一度表示する
```

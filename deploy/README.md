# 本番で動かす

オンプレのKubernetesで動かす。設定は `k8s/` にあり、クラスタの中の [Flux](https://fluxcd.io/) が取りに来て反映する。クラスタへの入口を外に開ける必要はない。

| 役割 | 使うもの |
| --- | --- |
| 設定の反映 | Flux（Flux Operatorで入れる） |
| 入口 | Gateway API（Envoy Gateway）。HTTPの80番 |
| DB | CloudNativePG（PostgreSQL 19） |
| DBのバックアップ | Barman Cloud Plugin。非公開のR2のバケットへ、毎日の全体と、その後の変更を続けて送る。30日分を残す |
| 写真の保存先 | RustFS。バックアップせず、公開した写真をR2から戻す |
| 鍵やパスワード | SOPSとage。暗号化してリポジトリに置く |

```
k8s/bootstrap/   Fluxと、設定の取り込み元
k8s/clusters/    Fluxが反映する順番
k8s/platform/    アプリが使う部品（cert-manager、CloudNativePG、Envoy Gatewayなど）
k8s/app/         アプリ、DB、写真の保存先、入口
k8s/production/  本番だけの値と、暗号化した鍵やパスワード
k8s/restore/     DBをバックアップから作り直す設定
e2e/             使い捨てのクラスタで、起動から復元まで確かめるテスト
```

## 必要なもの

- Kubernetes 1.35から1.37のクラスタ。既定のStorageClassと、LoadBalancerのServiceが使え、80番が空いていること
- クラスタから、R2、ghcr.io、quay.io、Docker Hubへ出られること
- 部品がすでに入っていれば、`k8s/platform/kustomization.yaml` から外す。同じ部品を2つ入れると壊れる。k3sには、Gateway APIの型（`gateway-api.yaml`）が最初から入っている。Traefikも80番を使っているので、止めるか、ポートを変える
- 公開用とは別の、非公開のR2のバケット。そのバケットだけを読み書きできるAPIトークンも作る
- `read:packages` だけを付けた、GitHubの個人用アクセストークン（classic）

## 初めて動かす

1. `k8s/production/backup.yaml` に、R2のバケット名とアカウントIDを入れる。
2. 鍵とパスワードを作る。上の2つのトークンを聞かれる。

   ```sh
   mise run k8s:secrets
   ```

   リポジトリの直下にできる `age.key` は、**リポジトリにもクラスタにも頼らない場所に保管する**。これがないと、クラスタを失ったときに何も戻せない。コミットはされない。
3. 変更をmainに入れ、版のタグを付ける。GitHub Actionsが、イメージと設定を作る。

   ```sh
   git tag v1.0.0 && git push origin v1.0.0
   ```
4. リリースが終わったら、クラスタにFluxを入れる。kubectlが正しいクラスタを向いていることを先に確かめる。

   ```sh
   kubectl config current-context
   mise run k8s:bootstrap
   kubectl -n flux-system get kustomizations --watch  # appがReadyになるまで待つ
   ```
5. 最初の年度を作る。表示されたパスワードで、次のアドレスにログインする。

   ```sh
   kubectl -n denpafest-admin exec deploy/denpafest-admin -- \
     denpafest-admin create-festival --year 2027 --edition 30 --name 第30回電波祭
   kubectl -n denpafest-admin get gateway  # ADDRESS
   ```
6. バックアップができていることを確かめる。`completed` になればよい。

   ```sh
   kubectl -n denpafest-admin get backups
   ```

## 更新する

mainで新しい版のタグを付ける。数分でクラスタに反映される。更新の間、アプリは短く止まる。

前の版に戻すときは、GitHub Actionsの「Release」を、戻したい版を入れて実行する。DBの形が変わった後は、前の版のアプリが動かないことがある。

鍵やパスワードを変えるときは、次で開いて書き換え、新しい版を出す。`SECRET_KEY` を変えると、発行済みのパスワードがすべて使えなくなる。

```sh
SOPS_AGE_KEY_FILE=age.key sops edit deploy/k8s/production/secrets.sops.yaml
kubectl -n denpafest-admin rollout restart deployment/denpafest-admin  # 反映された後
```

## DBを復元する

復元すると、**今のDBは消え、バックアップの状態に置き換わる**。今のDBがまだ動いていて、壊れた変更だけを戻したいなら、先に画面の監査ログから戻せないかを確かめる。

クラスタを丸ごと失ったときは、2でリリースしてから、新しいクラスタで「初めて動かす」の4だけを行う。

1. アプリを止める。

   ```sh
   flux suspend kustomization app
   kubectl -n denpafest-admin scale deployment/denpafest-admin --replicas=0
   ```
2. `k8s/production/kustomization.yaml` の `components` の行を有効にする。途中の時刻に戻すときは、`k8s/restore/kustomization.yaml` に時刻を書く。mainに入れ、新しい版のタグを付けて、リリースが終わるまで待つ。
3. 今のDBを消し、作り直す。

   ```sh
   kubectl -n denpafest-admin delete cluster/db scheduledbackup/db deployment/denpafest-admin
   flux reconcile source oci flux-system
   flux resume kustomization app
   ```
4. ログインして、データを確かめる。パスワードは変わらない。
5. `kubectl -n denpafest-admin get backups` で、新しいバックアップができていることを確かめる。

`components` の行は、復元した後も残す。次に復元するときは、`k8s/restore/kustomization.yaml` の番号を1つずつ増やす。

## 写真を戻す

写真の保存先を失ったら、R2から戻す。一度も公開していない写真は戻せない。何度実行してもよい。

```sh
kubectl -n denpafest-admin rollout restart deployment/denpafest-admin  # バケットを作り直す
kubectl -n denpafest-admin rollout status deployment/denpafest-admin
kubectl -n denpafest-admin exec deploy/denpafest-admin -- denpafest-admin restore-images
```

## 確かめる

`k8s.yaml` のワークフローが、`deploy/` を変えるPRごとに、使い捨てのクラスタで、起動、バックアップ、DBと写真の消失、復元を続けて確かめる。本番とR2には触らない。

#!/usr/bin/env bash
# Deploy to a disposable cluster, lose the database and the images, and restore them.
# Needs the image denpafest-admin in Docker. It rewrites deploy/k8s, so CI runs it on a fresh checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
export KUBECONFIG=$work/kubeconfig SOPS_AGE_KEY_FILE=$work/age.key
step() { printf '\n== %s\n' "$*"; }
# retry SECONDS COMMAND...
retry() {
  local end=$((SECONDS + $1)); shift
  until "$@"; do
    ((SECONDS < end)) || { echo "timed out: $*" >&2; return 1; }
    sleep 2
  done
}

step 'create a cluster'
k3d cluster create e2e --image rancher/k3s:v1.37.4-k3s1 --registry-create registry:127.0.0.1:5000 \
  --port 127.0.0.1:8080:80@loadbalancer --k3s-arg '--disable=traefik,gateway-api-crd@server:*' \
  --kubeconfig-update-default=false --wait
k3d kubeconfig get e2e > "$KUBECONFIG"
kubectl apply -f e2e/r2.yaml

step 'release'
docker tag denpafest-admin 127.0.0.1:5000/app
docker push --quiet 127.0.0.1:5000/app
image=$(docker inspect 127.0.0.1:5000/app --format '{{range .RepoDigests}}{{println .}}{{end}}' | grep -m1 -o 'sha256:.*')
(cd k8s/app && kustomize edit set image "denpafest-admin=registry:5000/app@$image")
rm -f k8s/production/*.sops.yaml
printf '%s\n' e2e-access-key e2e-secret-access-key e2e unused | ./init-secrets.sh
yq -i '.spec.configuration.destinationPath = "s3://backup" |
  .spec.configuration.endpointURL = "http://r2.r2:9000"' k8s/production/backup.yaml
release() {
  flux push artifact oci://127.0.0.1:5000/manifests:production \
    --path=k8s --source=e2e --revision="$1@sha1:$(git rev-parse HEAD)" --insecure-registry
}
release first
yq '.spec.sync.url = "oci://registry:5000/manifests" |
  .spec.kustomize.patches = [{
    "target": {"kind": "OCIRepository"},
    "patch": "- {op: add, path: /spec/insecure, value: true}"
  }]' k8s/bootstrap/flux.yaml > "$work/flux.yaml"

step 'bootstrap'
./bootstrap.sh "$work/flux.yaml"
retry 120 kubectl -n flux-system get kustomization/app
kubectl -n flux-system wait kustomization/app --for=condition=Ready --timeout=15m

app() { kubectl -n denpafest-admin exec deploy/denpafest-admin -c app -- denpafest-admin "$@"; }
http() {
  curl --fail-with-body --silent --show-error --cookie-jar "$work/cookies" --cookie "$work/cookies" "$@"
}
call() {
  http -H 'content-type: application/json' -H 'festival-year: 2027' -d "$2" \
    "http://127.0.0.1:8080/api/denpafest.admin.v1.$1"
}
uuid() { cat /proc/sys/kernel/random/uuid; }
news=$(uuid) later=$(uuid)

step 'use the app through the gateway'
retry 120 http -o /dev/null http://127.0.0.1:8080/healthz
app create-festival --year 2027 --edition 30 --name e2e > "$work/password"
password=$(tail -1 "$work/password")
call AuthService/Login "{\"password\":\"$password\"}"
organization=$(call AuthService/GetSession '{}' | jq -r .organization.id)
call FestivalDayService/CreateFestivalDay "{\"id\":\"$(uuid)\",\"content\":{
  \"date\":\"2027-11-06\",\"opensAt\":\"10:00\",\"closesAt\":\"16:00\"}}"
version=$(call SyncService/GetSyncStatus '{}' | jq -r .settingsVersion)
call SyncService/UpdateSyncDestination "{\"version\":\"$version\",\"endpoint\":\"http://r2.r2:9000\",
  \"bucket\":\"public\",\"accessKeyId\":\"e2e-access-key\",\"secretAccessKey\":\"e2e-secret-access-key\"}"
create_news() {
  call NewsService/CreateNews "{\"id\":\"$1\",\"organizationId\":\"$organization\",\"title\":\"$2\"}"
}
create_news "$news" before
# The smallest PNG, 1x1.
base64 -d > "$work/photo.png" <<< iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==
photo=$(http --data-binary "@$work/photo.png" \
  "http://127.0.0.1:8080/api/images?year=2027&organization_id=$organization" | jq -r .id)
content=$(call NewsService/GetNews "{\"id\":\"$news\"}" | jq -c --arg id "$news" --arg photo "$photo" \
  '{id: $id, version, content: (.content + {body: "e2e", status: "PUBLISH_STATUS_PUBLISHED", imageIds: [$photo]})}')
call NewsService/UpdateNews "$content"
call FestivalService/PublishFestival '{}'
call SyncService/PublishNow '{}' | tee "$work/published"
grep -q SUCCEEDED "$work/published"
get_photo() { http -o "$1" "http://127.0.0.1:8080/api/images/$photo?year=2027"; }
get_photo "$work/original.webp"

step 'back up'
backed_up() {
  [ "$(kubectl -n denpafest-admin get backups -o jsonpath='{.items[*].status.phase}')" = completed ]
}
retry 300 backed_up
# This change is only in the WAL, not in the base backup.
create_news "$later" after
sql() { kubectl -n denpafest-admin exec db-1 -c postgres -- psql -Atc "$1"; }
wal=$(sql 'select pg_walfile_name(pg_switch_wal())')
archived() { [ "$(sql "select last_archived_wal >= '$wal' from pg_stat_archiver")" = t ]; }
retry 120 archived

step 'lose the database and the images'
flux suspend kustomization app
kubectl -n denpafest-admin delete cluster/db scheduledbackup/db deployment/denpafest-admin statefulset/rustfs
kubectl -n denpafest-admin delete pvc --all --timeout=2m
retry 60 sh -c '[ -z "$(kubectl -n denpafest-admin get pods -o name)" ]'

step 'restore the database'
(cd k8s/production && kustomize edit add component ../restore)
release second
flux reconcile source oci flux-system
flux resume kustomization app --timeout=10m
kubectl -n flux-system wait kustomization/app --for=condition=Ready --timeout=10m
retry 120 http -o /dev/null http://127.0.0.1:8080/healthz
# The password still works, because SECRET_KEY is in the repository.
call AuthService/Login "{\"password\":\"$password\"}"
call NewsService/GetNews "{\"id\":\"$news\"}" | jq -e '.content.title == "before"'
call NewsService/GetNews "{\"id\":\"$later\"}" | jq -e '.content.title == "after"'
retry 300 backed_up

step 'restore the images'
! get_photo "$work/lost.webp" 2> /dev/null
app restore-images | tee "$work/restored"
grep -q '^restored: 1, already there: 0, not found: 0$' "$work/restored"
get_photo "$work/restored.webp"
cmp "$work/original.webp" "$work/restored.webp"

step 'done'
k3d cluster delete e2e

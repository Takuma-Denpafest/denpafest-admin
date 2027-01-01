#!/usr/bin/env bash
# Create the encrypted secrets for production. See deploy/README.md.
set -euo pipefail
cd "$(dirname "$0")/k8s/production"
key=${SOPS_AGE_KEY_FILE:-$PWD/../../../age.key}

for file in secrets.sops.yaml ghcr.sops.yaml; do
  if [ -e "$file" ]; then
    echo "$file already exists. To change a value, run: sops edit deploy/k8s/production/$file" >&2
    exit 1
  fi
done

ask() {
  local value
  read -rsp "$1: " value
  echo >&2
  [ -n "$value" ] || { echo "a value is required" >&2; exit 1; }
  printf %s "$value"
}
backup_id=$(ask 'Access key ID of the R2 bucket for database backups')
backup_secret=$(ask 'Secret access key of the R2 bucket for database backups')
github_user=$(ask 'GitHub user name')
github_token=$(ask 'GitHub token with read:packages')

[ -e "$key" ] || (umask 077 && age-keygen -o "$key")
recipient=$(age-keygen -y "$key")

# The plain text goes only through pipes and never touches the disk.
encrypt() {
  sops encrypt --age "$recipient" --encrypted-regex '^(data|stringData)$' \
    --input-type yaml --output-type yaml --filename-override "$1" /dev/stdin > "$1.tmp"
  mv "$1.tmp" "$1"
}
encrypt secrets.sops.yaml <<YAML
apiVersion: v1
kind: Secret
metadata:
  name: denpafest-admin
stringData:
  SECRET_KEY: $(openssl rand -base64 32)
  IMAGE_ACCESS_KEY_ID: $(openssl rand -hex 10)
  IMAGE_SECRET_ACCESS_KEY: $(openssl rand -hex 20)
---
apiVersion: v1
kind: Secret
metadata:
  name: db-backup
stringData:
  ACCESS_KEY_ID: "$backup_id"
  SECRET_ACCESS_KEY: "$backup_secret"
YAML
auth=$(printf '%s:%s' "$github_user" "$github_token" | base64 -w0)
encrypt ghcr.sops.yaml <<YAML
apiVersion: v1
kind: Secret
metadata:
  name: ghcr
type: kubernetes.io/dockerconfigjson
stringData:
  .dockerconfigjson: '{"auths":{"ghcr.io":{"auth":"$auth"}}}'
YAML

echo "created secrets.sops.yaml and ghcr.sops.yaml in deploy/k8s/production"
echo "keep $(realpath "$key") in a safe place: nothing can be restored without it"

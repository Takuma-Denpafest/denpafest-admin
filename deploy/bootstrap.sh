#!/usr/bin/env bash
# Install Flux into the current kubectl context. Safe to run again. See deploy/README.md.
set -euo pipefail
cd "$(dirname "$0")"
key=${SOPS_AGE_KEY_FILE:-$PWD/../age.key}
instance=${1:-k8s/bootstrap/flux.yaml}

echo "installing Flux into the cluster: $(kubectl config current-context)"
kubectl apply --server-side -k k8s/bootstrap
kubectl -n flux-system create secret generic sops-age --from-file=age.agekey="$key" \
  --dry-run=client -o yaml | kubectl apply --server-side -f -
SOPS_AGE_KEY_FILE=$key sops decrypt k8s/production/ghcr.sops.yaml \
  | kubectl -n flux-system apply --server-side -f -
kubectl -n flux-system rollout status deployment/flux-operator --timeout=5m
kubectl apply --server-side -f "$instance"
kubectl -n flux-system wait fluxinstance/flux --for=condition=Ready --timeout=10m

#!/usr/bin/env bash
# Bloque les actions de production : apply/install/upgrade/delete/patch/force.
# Strip les prefixes env-var pour éviter l'obfuscation (FOO=bar terraform apply).

set -euo pipefail

event=$(cat)
cmd=$(echo "$event" | jq -r '.tool_input.command // ""')

# Strip prefixes env-var : "FOO=bar BAR=baz terraform apply" → "terraform apply"
stripped=$(printf '%s' "$cmd" | sed -E 's/^([A-Z_]+=[^ ]+ +)+//')

case "$stripped" in
  "terraform apply"*|"terraform destroy"*)
    echo "::error::Refusé : terraform apply/destroy est Tier 1 humain." >&2
    exit 2
    ;;
  "helm install"*|"helm upgrade"*|"helm uninstall"*)
    echo "::error::Refusé : helm install/upgrade/uninstall est Tier 1 humain." >&2
    exit 2
    ;;
  "kubectl apply"*|"kubectl delete"*|"kubectl patch"*|"kubectl edit"*|"kubectl rollout"*|"kubectl scale"*)
    echo "::error::Refusé : kubectl mutate est Tier 1 humain." >&2
    exit 2
    ;;
  "git push --force"*|"git push -f"*|"git push origin -f"*)
    echo "::error::Refusé : git force-push est Tier 1 humain (peut écraser le travail des autres)." >&2
    exit 2
    ;;
  "git reset --hard"*)
    echo "::error::Refusé : git reset --hard est destructif (Tier 1 humain)." >&2
    exit 2
    ;;
  "rm -rf "*|"rm -fr "*)
    echo "::error::Refusé : rm -rf est destructif (Tier 1 humain)." >&2
    exit 2
    ;;
  "argocd app sync"*|"velero backup create"*|"velero restore create"*)
    echo "::error::Refusé : action argocd/velero mutate (Tier 1 humain)." >&2
    exit 2
    ;;
esac

exit 0

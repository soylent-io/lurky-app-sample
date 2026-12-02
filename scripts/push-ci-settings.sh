#!/usr/bin/env bash
# Copy filled-in values from the main clone's .env to GitHub Actions secrets
# (keys, tokens, signing credentials) and repository variables (non-secret
# settings such as URLs).
#
#   scripts/push-ci-settings.sh [--dry-run] [--env FILE] [--repo OWNER/NAME]
#
# Only known variable names (see dot.env) are pushed, and only when non-empty.
# Secret values are never printed; --dry-run lists the names that would be set.
# The repository defaults to the one `gh repo view` reports for the clone holding this script.
# Requires: gh (authenticated) unless --dry-run.
set -euo pipefail

SECRETS=(
  APPLE_CERTIFICATE_P12 APPLE_CERTIFICATE_PASSWORD APPLE_TEAM_ID
  APPLE_API_KEY_ID APPLE_API_ISSUER APPLE_API_KEY_P8
  AZURE_TENANT_ID AZURE_CLIENT_ID AZURE_CLIENT_SECRET
  AZURE_TRUSTED_SIGNING_ENDPOINT AZURE_TRUSTED_SIGNING_ACCOUNT AZURE_CERTIFICATE_PROFILE
  WINDOWS_PFX_BASE64 WINDOWS_PFX_PASSWORD
)
# Read in workflows as `vars.NAME`.
VARIABLES=()

DRY_RUN=0
ENV_FILE=""
REPO=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run) DRY_RUN=1; shift ;;
    --env) ENV_FILE="$2"; shift 2 ;;
    --repo) REPO="$2"; shift 2 ;;
    -h|--help) sed -n '2,/^set /{/^#/p;}' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

# shellcheck source-path=SCRIPTDIR source=lib/dotenv.sh
. "$(dirname "$0")/lib/dotenv.sh"
[[ -n "$ENV_FILE" ]] || ENV_FILE="$(dotenv_main_file "$(dirname "$0")")"
[[ -f "$ENV_FILE" ]] || { echo "No .env at $ENV_FILE (cp dot.env .env and fill it in)" >&2; exit 1; }
if [[ $DRY_RUN -eq 0 ]]; then
  command -v gh >/dev/null || { echo "gh not found" >&2; exit 1; }
  [[ -n "$REPO" ]] || REPO="$(cd "$(dirname "$0")" && gh repo view --json nameWithOwner -q .nameWithOwner)"
  echo "Setting secrets and variables for $REPO"
fi

# push KIND NAME...: sets each non-empty NAME as a `gh KIND` (secret or variable).
push() {
  local kind="$1" count=0 name val
  shift
  for name in "$@"; do
    val="$(dotenv_value "$ENV_FILE" "$name")"
    [[ -n "$val" ]] || continue
    if [[ $DRY_RUN -eq 1 ]]; then
      echo "would set $kind $name"
    else
      printf '%s' "$val" | gh "$kind" set "$name" --repo "$REPO"
      echo "set $kind $name"
    fi
    count=$((count + 1))
  done
  if [[ $DRY_RUN -eq 1 ]]; then echo "$count ${kind}(s) would be set."; else echo "$count ${kind}(s) set for $REPO."; fi
}

push secret "${SECRETS[@]}"
push variable ${VARIABLES[@]+"${VARIABLES[@]}"}  # bash 3.2: empty array with set -u

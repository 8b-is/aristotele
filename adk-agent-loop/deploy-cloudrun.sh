#!/usr/bin/env bash
set -euo pipefail

PROJECT_ID="${FIREBASE_PROJECT_ID:-ailogic-74fae}"
REGION="${CLOUD_RUN_REGION:-us-central1}"
SERVICE_NAME="${CLOUD_RUN_SERVICE:-aristotele-adk-loop}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

BILLING_ENABLED="$(gcloud billing projects describe "$PROJECT_ID" --format="value(billingEnabled)" 2>/dev/null || echo "False")"
if [[ "$BILLING_ENABLED" != "True" ]]; then
  echo "Cloud Run requires an active billing account on GCP project '$PROJECT_ID'." >&2
  echo "Link or reopen a billing account in Google Cloud Console, then re-run:" >&2
  echo "  $0" >&2
  exit 1
fi

gcloud services enable \
  run.googleapis.com \
  cloudbuild.googleapis.com \
  artifactregistry.googleapis.com \
  --project="$PROJECT_ID"

gcloud run deploy "$SERVICE_NAME" \
  --project="$PROJECT_ID" \
  --region="$REGION" \
  --source="$SCRIPT_DIR" \
  --allow-unauthenticated \
  --port=8080 \
  --set-env-vars="ARISTOTELE_ENV=production,FIREBASE_PROJECT_ID=$PROJECT_ID"

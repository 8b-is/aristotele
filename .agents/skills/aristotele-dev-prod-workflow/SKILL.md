---
name: aristotele-dev-prod-workflow
description: Operate Aristotele's Development vs. Production Firebase backend (ailogic-74fae), Auth (Email/Password + Google Sign-In), owner-scoped Firestore Rules, Emulators, Web Push VAPID config, BigQuery datasets, Cloud Logging, and ADK-Rust behind-the-scenes loop.
---

# Aristotele Dev & Prod Firebase / ADK Workflow

Use this skill when developing, testing with emulators, deploying, or debugging Aristotele across its isolated **Development** and **Production** environments on Firebase project `ailogic-74fae` (`1031258784135`).

## Environment Separation Matrix

| Dimension | Development (`dev` / `localhost`) | Production (`prod` / hosted) |
| :--- | :--- | :--- |
| **Firebase Project ID** | `ailogic-74fae` | `ailogic-74fae` |
| **Registered Web App** | `Aristotele Studio (Dev)` | `Aristotele Studio` |
| **Firebase App ID** | `1:1031258784135:web:444362aad8a51eb35d5322` | `1:1031258784135:web:bf91ebb9b86dc7395d5322` |
| **Auth / DB Routing** | Auth Emulator `127.0.0.1:9099`, Firestore Emulator `127.0.0.1:8180`, Hosting `127.0.0.1:5175`, Emulator UI `127.0.0.1:4100` | Live Firebase Auth (`ailogic-74fae.firebaseapp.com`) & Cloud Firestore |
| **App Check** | Debug token enabled (`FIREBASE_APPCHECK_DEBUG_TOKEN=true`) | reCAPTCHA Enterprise site key (`FIREBASE_APPCHECK_DEBUG_TOKEN=false`) |
| **BigQuery Table** | `ailogic-74fae.aristotele_dev.agent_events` | `ailogic-74fae.aristotele_prod.agent_events` |
| **Cloud Log Name** | `projects/ailogic-74fae/logs/aristotele-dev` | `projects/ailogic-74fae/logs/aristotele-prod` |
| **ADK-Rust Loop Flag** | `ARISTOTELE_ENV=development` / `--env dev` | `ARISTOTELE_ENV=production` / `--env prod` |

## Secret Storage Hygiene

- **Never commit** service account JSONs, VAPID private keys, API keys, or populated `.env` files to git.
- Store private credentials only under `/Users/peterlodri/.aristotele/secrets/` (`chmod 700` dir, `chmod 600` files):
  - `firebase-admin-ailogic-74fae.json` (GCP Admin SDK service account JSON)
  - `firebase-ailogic-74fae.env` (`GOOGLE_APPLICATION_CREDENTIALS`, VAPID private/public keys, `FIREBASE_PROJECT_ID`)
- Keep only non-secret public SDK templates (`firebase-app/.env.development.example`, `firebase-app/.env.production.example`) in version control.

## Daily Developer Commands

```sh
# 1. Start local Firebase Emulators (Auth :9099, Firestore :8180, Hosting :5175, UI :4100)
cd firebase-app && npm run dev:emulators

# 2. Verify JS modules and JSON configuration
cd firebase-app && npm run check

# 3. Verify and test ADK-Rust behind-the-scenes loop offline (Dev telemetry)
cargo test --manifest-path adk-agent-loop/Cargo.toml
cargo run --manifest-path adk-agent-loop/Cargo.toml -- --check --env dev

# 4. Verify zero external crate deps & zero unsafe code in core 6-crate workspace
cargo clippy --workspace --all-targets -- -D warnings -F unsafe_code && cargo test --workspace
```

## Production Deploy Sequence (Project Owner)

1. Interactive Firebase login (service account JSON lacks `serviceusage.services.enable` to activate APIs):
   ```sh
   npx -y firebase-tools@latest login
   ```
2. Deploy Firestore Rules, composite indexes, Auth config, and Hosting:
   ```sh
   cd firebase-app
   npm run deploy:rules
   npm run deploy:auth
   npm run deploy:prod
   ```
3. Notice on `firebase.json`: Google OAuth `authorizedRedirectUris` rejects raw `127.0.0.1` IP literals — always list `http://localhost:<port>` alongside HTTPS origins (`https://ailogic-74fae.firebaseapp.com/__/auth/handler`, `https://8b-is.github.io/aristotele/studio.html`).

## Detailed References

- Firebase Hosting, Auth providers, Firestore Rules model & CLI scripts: [references/firebase-dev-prod.md](references/firebase-dev-prod.md)
- BigQuery partitioning & Cloud Logging JSON contract: [references/bigquery-logging.md](references/bigquery-logging.md)

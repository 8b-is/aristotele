# Firebase Dev vs. Prod Configuration & Security Rules Reference

Project: **`ailogic-74fae`** (Project Number: `1031258784135`).

## 1. Public Web SDK Configuration

Public client fields live in `firebase-app/src/firebase-env.js` and templates `firebase-app/.env.development.example` / `.env.production.example`:
- `authDomain`: `ailogic-74fae.firebaseapp.com`
- `storageBucket`: `ailogic-74fae.firebasestorage.app`
- `messagingSenderId`: `1031258784135`
- `VAPID_PUBLIC_KEY`: `BJR1a-JKtcQ2rIKdATxtNaLUvQuhBQHP0rzFxIfscsxK-47FMDOteVBzNpMFJ9xxDABsOGVoT-AoyEVY2OcSTeM` (safe public Web Push application server key; keep the corresponding private key only in `~/.aristotele/secrets/firebase-ailogic-74fae.env`).

`resolveEnvironment(explicitEnv)` automatically picks `"development"` on `127.0.0.1` / `localhost` unless overridden (`?env=production` or explicit flag), attaching Auth Emulator (`http://127.0.0.1:9099`) and Firestore Emulator (`127.0.0.1:8180`).

## 2. Authentication Providers (`firebase-app/src/auth.js`)

- **Email / Password:** `signUpWithEmail`, `signInWithEmail`, `resetPassword`
- **Google Sign-In:** `signInWithGoogle` (Popup flow with helpful `auth/unauthorized-domain` diagnostic)
- **Studio CSP (`crates/aristotele-ayefire/src/http.rs`):** `STUDIO_CSP` permits `https://*.firebaseapp.com` (`frame-src`), `https://accounts.google.com`, `https://identitytoolkit.googleapis.com`, `https://securetoken.googleapis.com`, `https://firestore.googleapis.com`, and local emulator ports (`http://127.0.0.1:8180`, `http://127.0.0.1:9099`, `http://localhost:8180`, `http://localhost:9099`).

## 3. Firestore Data Model & Security Rules (`firebase-app/firestore.rules`)

All user documents are strictly owner-scoped under `users/{userId}` where `request.auth != null && request.auth.uid == userId`:
- `users/{userId}` — `uid` (immutable), `email`, `displayName`, `photoURL` (empty or `https://`), `environment` (`development` | `production`), `createdAt` (immutable), `updatedAt`
- `users/{userId}/sessions/{sessionId}` — chat transcript list (`<= 100` messages), `title` (`<= 120` chars), `pinned`, `environment`, `updatedAt`; composite index in `firestore.indexes.json` on `sessions` (`environment` ASC, `updatedAt` DESC)
- `users/{userId}/memory/{docId}` — synced Honcho / MemPalace markdown (`<= 200000` chars)
- `users/{userId}/engrams/{engramId}` — O(1) pinned Engrams (`hits >= 0`, `prompt <= 8192`, `response <= 65536`)
- Default catch-all deny (`match /{document=**} { allow read, write: if false; }`).

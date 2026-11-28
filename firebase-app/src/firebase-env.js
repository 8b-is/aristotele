/**
 * Environment-aware Firebase Initialization for Aristotele (Project: ailogic-74fae).
 * Distinguishes Development (Emulators on 127.0.0.1:9099 / :8180 + Debug App Check)
 * from Production (hosted ailogic-74fae endpoints). Never embeds private keys.
 */

import { getApp, getApps, initializeApp } from "firebase/app";
import { connectAuthEmulator, getAuth } from "firebase/auth";
import { connectFirestoreEmulator, getFirestore } from "firebase/firestore";
import { ReCaptchaEnterpriseProvider, initializeAppCheck } from "firebase/app-check";

export const VAPID_PUBLIC_KEY =
  "BJR1a-JKtcQ2rIKdATxtNaLUvQuhBQHP0rzFxIfscsxK-47FMDOteVBzNpMFJ9xxDABsOGVoT-AoyEVY2OcSTeM";

export const APP_CHECK_SITE_KEY =
  "6LfNzzYuAAAAALtPp5Y_3dQv-KrID2oykF3Q60B4";

export const FIREBASE_CONFIGS = {
  production: {
    apiKey: "AIzaSyAdIq9cpZy7FrqQe3R6pU8HNI076D1jJSk",
    authDomain: "ailogic-74fae.firebaseapp.com",
    projectId: "ailogic-74fae",
    storageBucket: "ailogic-74fae.firebasestorage.app",
    messagingSenderId: "1031258784135",
    appId: "1:1031258784135:web:bf91ebb9b86dc7395d5322",
  },
  development: {
    apiKey: "AIzaSyAdIq9cpZy7FrqQe3R6pU8HNI076D1jJSk",
    authDomain: "ailogic-74fae.firebaseapp.com",
    projectId: "ailogic-74fae",
    storageBucket: "ailogic-74fae.firebasestorage.app",
    messagingSenderId: "1031258784135",
    appId: "1:1031258784135:web:444362aad8a51eb35d5322",
  },
};

export function resolveEnvironment(explicitEnv) {
  if (explicitEnv === "development" || explicitEnv === "dev") return "development";
  if (explicitEnv === "production" || explicitEnv === "prod") return "production";
  if (
    typeof location !== "undefined" &&
    (location.hostname === "127.0.0.1" || location.hostname === "localhost")
  ) {
    return "development";
  }
  return "production";
}

let emulatorAttached = false;

/**
 * Initialize Firebase App, Auth, Firestore, and optional App Check for dev or prod.
 */
export function initFirebaseBackend({
  environment,
  firebaseConfig,
  useEmulators,
  appCheckSiteKey = APP_CHECK_SITE_KEY,
} = {}) {
  const env = resolveEnvironment(environment);
  const cfg = firebaseConfig || FIREBASE_CONFIGS[env];
  const app = getApps().length ? getApp() : initializeApp(cfg);

  if (appCheckSiteKey && typeof globalThis !== "undefined") {
    if (env === "development") {
      globalThis.FIREBASE_APPCHECK_DEBUG_TOKEN = true;
    }
    initializeAppCheck(app, {
      provider: new ReCaptchaEnterpriseProvider(appCheckSiteKey),
      isTokenAutoRefreshEnabled: true,
    });
  }

  const auth = getAuth(app);
  const db = getFirestore(app);
  const wantEmulator =
    typeof useEmulators === "boolean" ? useEmulators : env === "development";

  if (wantEmulator && !emulatorAttached) {
    connectAuthEmulator(auth, "http://127.0.0.1:9099", { disableWarnings: true });
    connectFirestoreEmulator(db, "127.0.0.1", 8180);
    emulatorAttached = true;
  }

  return { app, auth, db, environment: env, emulators: emulatorAttached };
}

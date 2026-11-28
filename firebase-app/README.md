# Aristotele × Firebase AI Logic (`firebase-app`)

Turnkey Firebase Hosting & Web SDK scaffold for **Aristotele `v0.6.0` (#BuildHybridAI 2026 Edition)**.

## What Is Inside

- `package.json`: Pins official `firebase@^13.4.0` (`firebase/app`, `firebase/ai`, `firebase/app-check`).
- `firebase.json`: Firebase Hosting config serving `public/index.html` with clean rewrites and `no-cache` HTML headers.
- `src/hybrid-router.js`: Clean ES module wrapping `GoogleAIBackend`, `AgentPlatformBackend`, `InferenceMode` (`PREFER_ON_DEVICE`, `ONLY_ON_DEVICE`, `PREFER_IN_CLOUD`, `ONLY_IN_CLOUD`), streaming `generateContentStream`, `inferenceSource` telemetry, multimodal `inlineData`, and `ReCaptchaEnterpriseProvider` App Check.
- `public/index.html`: Standalone **Aristotele Hybrid AI Studio** matching the embedded `aristotele app` Web UI, complete with `localStorage` persistence when running purely in the browser and seamless upgrades when connected to a local `aristotele app` daemon.

## Quick Start

```sh
# 1. Verify module syntax
npm run check

# 2. Install Firebase SDK dependencies
npm install

# 3. Preview locally with Firebase Emulator Suite
npm run serve

# 4. Deploy to Firebase Hosting
npx firebase login
npx firebase use --add
npm run deploy
```

You can also paste your Firebase web config JSON directly inside the Studio UI under **AI Models → Firebase AI Logic Hybrid Routing** and click **Test Hybrid Route** without rebuilding.

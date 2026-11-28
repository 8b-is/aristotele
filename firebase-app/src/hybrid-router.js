/**
 * Aristotele x Firebase AI Logic Hybrid Router (#BuildHybridAI 2026)
 *
 * Official Web SDK module combining:
 * - On-device Chrome Gemini Nano via Firebase AI Logic `InferenceMode`
 * - Cloud fallback / escalation via `GoogleAIBackend` or `AgentPlatformBackend`
 * - Multimodal `{ inlineData: { data, mimeType } }` parts
 * - Streaming tokens via `generateContentStream` + `inferenceSource` telemetry
 * - Optional Firebase App Check protection with localhost debug token support
 */

import { initializeApp } from "firebase/app";
import {
  AgentPlatformBackend,
  GoogleAIBackend,
  InferenceMode,
  getAI,
  getGenerativeModel,
} from "firebase/ai";
import {
  ReCaptchaEnterpriseProvider,
  initializeAppCheck,
} from "firebase/app-check";

export const DEFAULT_CLOUD_MODEL = "gemini-3.8-flash";

export const ROUTE_MODES = {
  prefer_on_device: InferenceMode.PREFER_ON_DEVICE,
  only_on_device: InferenceMode.ONLY_ON_DEVICE,
  prefer_in_cloud: InferenceMode.PREFER_IN_CLOUD,
  only_in_cloud: InferenceMode.ONLY_IN_CLOUD,
};

/**
 * Initialize Firebase App, optional App Check, and Firebase AI Logic model handle.
 */
export function createAristoteleHybridModel({
  firebaseConfig,
  backend = "google_ai",
  mode = "prefer_on_device",
  cloudModel = DEFAULT_CLOUD_MODEL,
  systemInstruction = "",
  googleSearchGrounding = false,
  functionDeclarations = [],
  appCheckSiteKey = "",
  appCheckDebug = false,
}) {
  const app = initializeApp(firebaseConfig);

  if (appCheckSiteKey) {
    if (appCheckDebug && typeof globalThis !== "undefined") {
      globalThis.FIREBASE_APPCHECK_DEBUG_TOKEN = true;
    }
    initializeAppCheck(app, {
      provider: new ReCaptchaEnterpriseProvider(appCheckSiteKey),
      isTokenAutoRefreshEnabled: true,
    });
  }

  const aiBackend =
    backend === "agent_platform" || backend === "vertex_ai"
      ? new AgentPlatformBackend()
      : new GoogleAIBackend();

  const ai = getAI(app, { backend: aiBackend });
  const inferenceMode =
    ROUTE_MODES[mode] ?? InferenceMode.PREFER_ON_DEVICE;

  const tools = [];
  if (googleSearchGrounding) {
    tools.push({ googleSearch: {} });
  } else if (Array.isArray(functionDeclarations) && functionDeclarations.length > 0) {
    tools.push({ functionDeclarations });
  }

  return getGenerativeModel(ai, {
    mode: inferenceMode,
    inCloudParams: {
      model: cloudModel || DEFAULT_CLOUD_MODEL,
      ...(systemInstruction ? { systemInstruction } : {}),
      ...(tools.length > 0 ? { tools } : {}),
    },
    onDeviceParams: {
      createOptions: {
        ...(systemInstruction ? { systemPrompt: systemInstruction } : {}),
        expectedInputs: [{ type: "text" }, { type: "image" }, { type: "audio" }],
        expectedOutputs: [{ type: "text" }],
      },
    },
  });
}

/**
 * Build multimodal Firebase AI request parts from prompt text and optional base64 media
 * (images, PDFs, audio, or video via `{ inlineData: { data, mimeType } }`).
 */
export function buildHybridParts(prompt, media = []) {
  const parts = [];
  if (prompt) {
    parts.push(prompt);
  }
  for (const item of media) {
    if (item && item.data && item.mimeType) {
      parts.push({
        inlineData: {
          data: item.data,
          mimeType: item.mimeType,
        },
      });
    }
  }
  return parts;
}

/**
 * Execute a streaming or single-shot hybrid generation call and surface `inferenceSource`.
 */
export async function runHybridTurn({
  model,
  prompt,
  images = [],
  onChunk = null,
}) {
  const parts = buildHybridParts(prompt, images);
  const t0 = performance.now();

  if (typeof model.generateContentStream === "function") {
    const streamResult = await model.generateContentStream(parts);
    let text = "";
    for await (const chunk of streamResult.stream) {
      const delta = chunk.text();
      if (delta) {
        text += delta;
        if (onChunk) onChunk(delta, text);
      }
    }
    const finalResponse = await streamResult.response;
    const finalText = text || finalResponse.text();
    return {
      text: finalText,
      inferenceSource: finalResponse.inferenceSource || "UNKNOWN",
      latencyMs: Math.round(performance.now() - t0),
    };
  }

  const result = await model.generateContent(parts);
  const response = await result.response;
  return {
    text: response.text(),
    inferenceSource: response.inferenceSource || "UNKNOWN",
    latencyMs: Math.round(performance.now() - t0),
  };
}

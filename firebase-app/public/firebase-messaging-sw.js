// Aristotele Firebase Messaging Service Worker (Project: ailogic-74fae)
// Public client config only — VAPID private keys are never embedded in client code.

self.addEventListener("install", () => {
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(self.clients.claim());
});

self.addEventListener("push", (event) => {
  let payload = { title: "Aristotele Studio", body: "Background task update ready." };
  if (event.data) {
    try {
      const parsed = event.data.json();
      payload = {
        title: (parsed.notification && parsed.notification.title) || parsed.title || payload.title,
        body: (parsed.notification && parsed.notification.body) || parsed.body || payload.body,
      };
    } catch {
      payload.body = event.data.text() || payload.body;
    }
  }
  event.waitUntil(
    self.registration.showNotification(payload.title, {
      body: payload.body,
      icon: "./icons/icon-192.png",
    }),
  );
});

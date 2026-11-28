// Aristotele Firebase Messaging Service Worker (Project: ailogic-74fae)
// Public client config only — VAPID private keys are never embedded in client code.

self.addEventListener("install", () => {
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(self.clients.claim());
});

self.addEventListener("push", (event) => {
  let payload = {
    title: "Aristotele Studio",
    body: "Background task update ready.",
    hitl: false,
    data: {},
  };
  if (event.data) {
    try {
      const parsed = event.data.json();
      const rawData = parsed.data || {};
      payload = {
        title: (parsed.notification && parsed.notification.title) || parsed.title || payload.title,
        body: (parsed.notification && parsed.notification.body) || parsed.body || payload.body,
        hitl: Boolean(rawData.hitl || rawData.hitlAction || parsed.hitl),
        data: rawData,
      };
    } catch {
      payload.body = event.data.text() || payload.body;
    }
  }
  const opts = {
    body: payload.body,
    icon: "./icons/icon-192.png",
    tag: payload.hitl ? "aristotele-hitl" : "aristotele-status",
    data: payload.data,
  };
  if (payload.hitl) {
    opts.actions = [
      { action: "approve", title: "Approve & Run" },
      { action: "private", title: "Force On-Device" },
    ];
  }
  event.waitUntil(self.registration.showNotification(payload.title, opts));
});

self.addEventListener("notificationclick", (event) => {
  const action = event.action || "focus";
  const notifData = (event.notification && event.notification.data) || {};
  event.notification.close();

  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((clientsList) => {
      const msg = { type: "ARISTOTELE_HITL_ACTION", action, data: notifData };
      for (const client of clientsList) {
        if ("focus" in client) client.focus();
        client.postMessage(msg);
        return;
      }
      if (self.clients.openWindow) {
        return self.clients.openWindow("./").then((win) => {
          if (win) win.postMessage(msg);
        });
      }
      return undefined;
    }),
  );
});

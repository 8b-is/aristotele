/**
 * User-scoped Cloud Firestore persistence for Aristotele Studio (ailogic-74fae).
 *
 * Collections (strictly scoped under `users/{uid}`):
 * - `users/{uid}`: profile & environment metadata
 * - `users/{uid}/sessions/{sessionId}`: chat transcripts + environment + updatedAt
 * - `users/{uid}/memory/{docId}`: synced Honcho / MemPalace markdown notes
 * - `users/{uid}/engrams/{engramId}`: pinned O(1) instant-answer entries
 */

import {
  collection,
  deleteDoc,
  doc,
  getDoc,
  getDocs,
  limit,
  onSnapshot,
  orderBy,
  query,
  serverTimestamp,
  setDoc,
  where,
} from "firebase/firestore";

export async function upsertUserProfile(db, user, environment = "production") {
  const ref = doc(db, "users", user.uid);
  const snap = await getDoc(ref);
  const payload = {
    uid: user.uid,
    email: user.email || "",
    displayName: user.displayName || "",
    photoURL: user.photoURL || "",
    environment,
    updatedAt: serverTimestamp(),
  };
  if (!snap.exists()) {
    payload.createdAt = serverTimestamp();
  }
  await setDoc(ref, payload, { merge: true });
  return ref;
}

export async function saveChatSession(db, uid, session, environment = "production") {
  const ref = doc(db, "users", uid, "sessions", String(session.id));
  await setDoc(
    ref,
    {
      uid,
      sessionId: String(session.id),
      title: String(session.title || "New chat").slice(0, 120),
      pinned: !!session.pinned,
      environment,
      messages: Array.isArray(session.messages) ? session.messages.slice(-100) : [],
      updatedAt: serverTimestamp(),
    },
    { merge: true },
  );
  return ref;
}

export async function listChatSessions(db, uid, environment = "production", maxRows = 30) {
  const q = query(
    collection(db, "users", uid, "sessions"),
    where("environment", "==", environment),
    orderBy("updatedAt", "desc"),
    limit(maxRows),
  );
  const snap = await getDocs(q);
  return snap.docs.map((d) => ({ id: d.id, ...d.data() }));
}

export function subscribeChatSessions(db, uid, environment, onChange) {
  const q = query(
    collection(db, "users", uid, "sessions"),
    where("environment", "==", environment),
    orderBy("updatedAt", "desc"),
    limit(25),
  );
  return onSnapshot(q, (snap) => {
    onChange(snap.docs.map((d) => ({ id: d.id, ...d.data() })));
  });
}

export async function deleteChatSession(db, uid, sessionId) {
  await deleteDoc(doc(db, "users", uid, "sessions", String(sessionId)));
}

export async function saveMemoryNote(db, uid, docId, content, environment = "production") {
  const ref = doc(db, "users", uid, "memory", String(docId));
  await setDoc(
    ref,
    {
      uid,
      docId: String(docId),
      content: String(content || ""),
      environment,
      updatedAt: serverTimestamp(),
    },
    { merge: true },
  );
  return ref;
}

export async function saveEngramEntry(db, uid, engram, environment = "production") {
  const id = String(engram.slot ?? engram.id ?? "default");
  const ref = doc(db, "users", uid, "engrams", id);
  await setDoc(
    ref,
    {
      uid,
      skill: String(engram.skill || "general"),
      prompt: String(engram.prompt || ""),
      response: String(engram.response || ""),
      hits: Number(engram.hits || 0),
      environment,
      updatedAt: serverTimestamp(),
    },
    { merge: true },
  );
  return ref;
}

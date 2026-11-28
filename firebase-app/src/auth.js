/**
 * Firebase Authentication helpers for Aristotele Studio:
 * - Email/Password registration, sign-in & password reset
 * - Google Sign-In (Popup) with unauthorized-domain diagnostics
 */

import {
  GoogleAuthProvider,
  createUserWithEmailAndPassword,
  onAuthStateChanged,
  sendPasswordResetEmail,
  signInWithEmailAndPassword,
  signInWithPopup,
  signOut,
  updateProfile,
} from "firebase/auth";

export async function signUpWithEmail(auth, email, password, displayName = "") {
  const cred = await createUserWithEmailAndPassword(auth, email, password);
  if (displayName && cred.user) {
    await updateProfile(cred.user, { displayName });
  }
  return cred.user;
}

export async function signInWithEmail(auth, email, password) {
  const cred = await signInWithEmailAndPassword(auth, email, password);
  return cred.user;
}

export async function signInWithGoogle(auth) {
  const provider = new GoogleAuthProvider();
  provider.addScope("profile");
  provider.addScope("email");
  try {
    const result = await signInWithPopup(auth, provider);
    const credential = GoogleAuthProvider.credentialFromResult(result);
    return {
      user: result.user,
      accessToken: credential ? credential.accessToken : null,
    };
  } catch (err) {
    if (err && err.code === "auth/unauthorized-domain") {
      throw new Error(
        `Domain '${location.hostname}' is not in Firebase Console -> Authentication -> Settings -> Authorized domains (add host without http:// or port).`,
      );
    }
    throw err;
  }
}

export function resetPassword(auth, email) {
  return sendPasswordResetEmail(auth, email);
}

export function signOutUser(auth) {
  return signOut(auth);
}

export function onAuthChange(auth, callback) {
  return onAuthStateChanged(auth, callback);
}

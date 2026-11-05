/** SHA-256 through WebCrypto only. */
export async function sha256(bytes: Uint8Array): Promise<Uint8Array> {
  // The copy gives WebCrypto a plain ArrayBuffer-backed view.
  const digest = await globalThis.crypto.subtle.digest("SHA-256", new Uint8Array(bytes));
  return new Uint8Array(digest);
}

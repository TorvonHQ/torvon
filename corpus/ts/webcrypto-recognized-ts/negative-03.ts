export function make(hash: string, data: ArrayBuffer) {
  return crypto.subtle.digest(hash, data);
}

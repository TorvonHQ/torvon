export function make(hash, data) {
  return crypto.subtle.digest(hash, data);
}

export function make(name) {
  return crypto.subtle.generateKey({ name }, true, []);
}

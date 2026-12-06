export function make(name: string) {
  return crypto.subtle.generateKey({ name }, true, []);
}

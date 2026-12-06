export const Maker = () => (
  <button onClick={() => crypto.subtle.generateKey({ name: "HMAC", hash: "SHA-256" }, true, ["sign"])}>new</button>
);

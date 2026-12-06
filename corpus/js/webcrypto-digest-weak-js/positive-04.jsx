export const Hasher = ({ data }) => (
  <button onClick={() => window.crypto.subtle.digest("SHA-1", data)}>hash</button>
);

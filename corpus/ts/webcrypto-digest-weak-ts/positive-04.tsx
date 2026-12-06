export const Hasher = ({ data }: { data: ArrayBuffer }) => (
  <button onClick={() => window.crypto.subtle.digest("SHA-1", data)}>hash</button>
);

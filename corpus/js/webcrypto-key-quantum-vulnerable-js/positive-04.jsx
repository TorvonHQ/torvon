export const Importer = ({ raw }) => (
  <button onClick={() => crypto.subtle.importKey("raw", raw, { name: "ECDH", namedCurve: "P-384" }, false, [])}>load</button>
);

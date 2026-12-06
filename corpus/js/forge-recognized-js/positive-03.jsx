import forge from "node-forge";

export const Hash = () => <button onClick={() => forge.md.sha384.create()}>hash</button>;

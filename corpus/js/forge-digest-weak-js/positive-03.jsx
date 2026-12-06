import forge from "node-forge";

export const Hash = () => <button onClick={() => forge.md.sha1.create()}>hash</button>;

import forge from "node-forge";
export function sign(privateKey, text) {
  const md = forge.md.sha256.create();
  md.update(text, "utf8");
  return privateKey.sign(md);
}

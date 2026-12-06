import * as forge from "node-forge";

export const hash = forge.md.sha512.create().update("a").digest();

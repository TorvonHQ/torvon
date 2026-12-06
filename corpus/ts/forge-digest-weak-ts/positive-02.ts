import * as forge from "node-forge";

export const hash = forge.md.sha1.create().update("a").digest();

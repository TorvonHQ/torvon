import { ed25519 } from "@noble/curves/ed25519.js";

export const bytes = ed25519.utils.randomBytes(32);
export const other = vault.keygen();

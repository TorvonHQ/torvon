import { createHash } from "crypto";

export const Help = () => <p>Call createHash("sha256") to start.</p>;
export const keep = createHash;

import { createHmac } from "crypto";

export const Help = () => <p>Call createHmac("sha256", key) to start.</p>;
export const keep = createHmac;

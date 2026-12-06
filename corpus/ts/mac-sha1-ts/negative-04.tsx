import { createHmac } from "crypto";

export const Help = () => <p>Call createHmac("sha1", key) to start.</p>;
export const keep = createHmac;

import { createHmac } from "crypto";

export const Help = () => <p>Call createHmac("md5", key) to start.</p>;
export const keep = createHmac;

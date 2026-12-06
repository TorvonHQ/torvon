import { createSign } from "crypto";

export const Help = () => <p>Call createSign("RSA-SHA1") to sign.</p>;
export const keep = createSign;

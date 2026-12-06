import { createSign } from "crypto";

export const Help = () => <p>Call createSign("RSA-SHA256") to sign.</p>;
export const keep = createSign;

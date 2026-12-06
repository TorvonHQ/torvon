import { createSign } from "crypto";

// createSign("RSA-SHA256");
/* createVerify("SHA384"); */
const note = 'createSign("RSA-SHA512")';
const text = `sign("sha256", data, key)`;
export const unused = createSign;

import { createSign } from "crypto";

// createSign("RSA-SHA1");
/* createVerify("sha1WithRSAEncryption"); */
const note = 'createSign("RSA-MD5")';
const text = `sign("sha1", data, key)`;
export const unused = createSign;

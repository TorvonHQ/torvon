import { falcon512 } from "@noble/post-quantum/falcon.js";

export const sign = (msg, secretKey) => falcon512.sign(msg, secretKey);

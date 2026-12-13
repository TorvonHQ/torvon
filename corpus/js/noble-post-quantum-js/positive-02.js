import { ml_dsa65 } from "@noble/post-quantum/ml-dsa.js";

export const sign = (msg, secretKey) => ml_dsa65.sign(msg, secretKey);

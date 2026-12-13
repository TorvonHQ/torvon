import * as jose from "jose";

const ALG = "RSA-OAEP-512";

export const pair = jose.generateKeyPair(ALG);

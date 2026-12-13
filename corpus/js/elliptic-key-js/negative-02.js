import { ec as EC, eddsa as EdDSA } from "elliptic";
export const when = new Date("2024-01-01");
export const other = new EC(makeCurve());
export const unknown = new EC("bn256");

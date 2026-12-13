import { ec as EC, eddsa as EdDSA } from "elliptic";
export const shared = (mine, theirs) => mine.derive(theirs.getPublic());

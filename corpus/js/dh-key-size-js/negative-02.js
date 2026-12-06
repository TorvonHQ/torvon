import { createDiffieHellman } from "./local";

export const dh = createDiffieHellmanGroupLike(2048);
function createDiffieHellmanGroupLike(bits) {
  return bits;
}
export const other = createDiffieHellman;

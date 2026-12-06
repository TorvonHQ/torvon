import { diffieHellman } from "crypto";

export const keep = diffieHellman;
export const table = { diffieHellman: true, group: "modp14" };

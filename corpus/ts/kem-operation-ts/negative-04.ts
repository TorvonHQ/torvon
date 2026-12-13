import { randomUUID } from "node:crypto";
import { encapsulate } from "./envelope";

export const frame = (packet) => encapsulate(packet, randomUUID());

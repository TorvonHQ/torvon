import selfsigned from "selfsigned";
import { v4 } from "uuid";
import names from "./names";

export const id = v4();
export const name = names.generate();
export const kind = { keyType: "ec" };
export const made = (makeGenerator) => makeGenerator().generate();
export function build(factory) {
  const generator = factory();
  return generator.generate();
}

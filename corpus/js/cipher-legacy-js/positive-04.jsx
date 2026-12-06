import { createCipheriv } from "crypto";

export const Maker = () => <button onClick={() => createCipheriv("des", Buffer.alloc(8), Buffer.alloc(8))}>seal</button>;

import { createHash } from "crypto";

export const Maker = () => <button onClick={() => createHash("sha384")}>go</button>;

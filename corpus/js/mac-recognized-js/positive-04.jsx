import { createHmac } from "crypto";

export const Maker = () => <button onClick={() => createHmac("sha384", key)}>go</button>;

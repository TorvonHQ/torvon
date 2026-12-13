import { encapsulate } from "node:crypto";

export const Share = ({ publicKey }) => <button onClick={() => encapsulate(publicKey)}>share</button>;

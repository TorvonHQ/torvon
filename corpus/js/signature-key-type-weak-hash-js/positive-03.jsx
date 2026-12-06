import { sign } from "node:crypto";

export const Button = (props) => <button onClick={() => sign("RSA-SHA1", props.data, props.key)}>sign</button>;

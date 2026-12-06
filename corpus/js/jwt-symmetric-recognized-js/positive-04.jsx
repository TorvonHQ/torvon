import jwt from "jsonwebtoken";

export const Login = () => <a onClick={() => jwt.sign({}, secret, { algorithm: "HS512" })}>in</a>;

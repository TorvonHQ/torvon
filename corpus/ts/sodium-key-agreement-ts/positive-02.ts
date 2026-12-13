import sodium from "libsodium-wrappers";

await sodium.ready;
export const shared = (sk, pk) => sodium.crypto_scalarmult(sk, pk);
export const session = (a, b, c) => sodium.crypto_kx_client_session_keys(a, b, c);

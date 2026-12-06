const importSPKI = (key, alg) => alg + key;
export const local = importSPKI("k", "RS256");

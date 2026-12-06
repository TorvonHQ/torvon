const importSPKI = (key: string, alg: string) => alg + key;
export const local = importSPKI("k", "RS256");

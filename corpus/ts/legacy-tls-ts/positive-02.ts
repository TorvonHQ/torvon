import https from "https";

export const agent = new https.Agent({ secureProtocol: "TLSv1_method" });

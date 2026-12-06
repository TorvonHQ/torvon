import https from "https";

export const agent = new https.Agent({ secureProtocol: "TLSv1_2_method" });

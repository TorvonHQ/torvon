import * as crypto from "crypto";

crypto.generateKeyPairSync("rsa", { modulusLength: 1024 });
crypto.generateKeyPairSync("dsa", { divisorLength: 224 });

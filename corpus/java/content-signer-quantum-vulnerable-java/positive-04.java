import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive04 {
    static final String ALG = "SHA256WithRSAEncryption";

    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder(ALG).build(key);
    }
}

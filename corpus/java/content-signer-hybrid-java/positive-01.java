import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive01 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("MLDSA65-RSA3072-PSS-SHA512").build(key);
    }
}

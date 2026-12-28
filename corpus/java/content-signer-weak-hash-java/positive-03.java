import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive03 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("ECDSAWITHSHA1").build(key);
    }
}

import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive10 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("GOST3411-2012-256WITHGOST3410-2012-256").build(key);
    }
}

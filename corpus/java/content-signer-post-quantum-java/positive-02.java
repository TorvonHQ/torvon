import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive02 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("SLH-DSA-SHA2-128S").build(key);
    }
}

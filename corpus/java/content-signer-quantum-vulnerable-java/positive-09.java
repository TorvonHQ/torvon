import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive09 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("SHA512(224)WITHRSA").build(key);
    }
}

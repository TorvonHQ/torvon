import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive07 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("GOST3411WITHECGOST3410").build(key);
    }
}

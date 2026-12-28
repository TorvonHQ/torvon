import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Positive04 {
    ContentSigner run(PrivateKey key) throws Exception {
        return new JcaContentSignerBuilder("DSAWITHSHA1").build(key);
    }
}

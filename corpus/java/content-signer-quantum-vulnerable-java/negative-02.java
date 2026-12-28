import java.security.PrivateKey;
import org.bouncycastle.operator.ContentSigner;
import org.bouncycastle.operator.jcajce.JcaContentSignerBuilder;

class Negative02 {
    ContentSigner run(PrivateKey key, String runtimeName) throws Exception {
        return new JcaContentSignerBuilder(runtimeName).build(key);
    }
}

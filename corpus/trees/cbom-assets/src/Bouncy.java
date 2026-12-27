// Bouncy Castle cases of spec 009. Never compiled.
import org.bouncycastle.crypto.digests.SHA1Digest;
import org.bouncycastle.crypto.engines.AESEngine;
import org.bouncycastle.crypto.engines.RSAEngine;
import org.bouncycastle.crypto.modes.GCMBlockCipher;
import org.bouncycastle.crypto.paddings.PaddedBufferedBlockCipher;
import org.bouncycastle.crypto.signers.DSADigestSigner;
import org.bouncycastle.crypto.signers.ECDSASigner;

class Bouncy {
    void engines() {
        new AESEngine();
        new SHA1Digest();
        new RSAEngine();
        new GCMBlockCipher(new AESEngine());
        new PaddedBufferedBlockCipher(new AESEngine());
        new DSADigestSigner(new ECDSASigner(), new SHA1Digest());
    }
}

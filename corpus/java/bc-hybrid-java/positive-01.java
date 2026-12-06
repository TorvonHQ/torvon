import org.bouncycastle.pqc.crypto.xwing.XWingKeyPairGenerator;

class Keys {
    Object generator() {
        return new XWingKeyPairGenerator();
    }
}

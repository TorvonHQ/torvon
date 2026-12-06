import org.bouncycastle.pqc.crypto.xwing.XWingKEMExtractor;

class Receiver {
    Object extractor(XWingPrivateKeyParameters key) {
        return new XWingKEMExtractor(key);
    }
}

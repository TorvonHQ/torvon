import org.bouncycastle.asn1.ASN1ObjectIdentifier;

class Negative04 {
    static class JcaContentSignerBuilder {
        JcaContentSignerBuilder(String label) {}
    }

    void run(ASN1ObjectIdentifier id) {
        new JcaContentSignerBuilder("SHA256withRSA");
    }
}

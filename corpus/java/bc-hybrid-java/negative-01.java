import org.bouncycastle.pqc.crypto.mlkem.MLKEMKeyPairGenerator;

class Keys {
    Object generator() {
        return new MLKEMKeyPairGenerator();
    }
}

import java.security.Signature;

class Positive05 {
    void run() throws Exception {
        Signature.getInstance("SHA256WITHPLAIN-ECDSA");
    }
}

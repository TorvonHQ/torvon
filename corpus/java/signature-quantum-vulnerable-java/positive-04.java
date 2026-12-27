import java.security.Signature;

class Positive04 {
    void run() throws Exception {
        Signature.getInstance("SHA256withSM2");
    }
}

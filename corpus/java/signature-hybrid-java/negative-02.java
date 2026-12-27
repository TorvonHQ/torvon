import java.security.Signature;

class Negative02 {
    void run() throws Exception {
        Signature.getInstance("SHA256withRSA");
    }
}

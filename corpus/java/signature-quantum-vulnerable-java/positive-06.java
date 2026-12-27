import java.security.Signature;

class Positive06 {
    void run() throws Exception {
        Signature.getInstance("SHA512(256)WITHRSA");
    }
}

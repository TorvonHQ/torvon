import java.security.Signature;

class Positive01 {
    void run() throws Exception {
        Signature.getInstance("MLDSA65-RSA3072-PSS-SHA512");
    }
}

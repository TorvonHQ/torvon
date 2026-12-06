import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String ALG = "X25519";
    void run(String runtimeName, int runtimeBits) throws Exception {
        KeyAgreement.getInstance(ALG);
    }
}

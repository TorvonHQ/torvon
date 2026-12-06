import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String CURVE = "secp384r1";
    void run(String runtimeName, int runtimeBits) throws Exception {
        new ECGenParameterSpec(CURVE);
    }
}

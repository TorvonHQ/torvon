import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final int BITS = 4096;
    void run(String runtimeName, int runtimeBits) throws Exception {
        new RSAKeyGenParameterSpec(BITS, RSAKeyGenParameterSpec.F4);
    }
}

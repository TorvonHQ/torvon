import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative01 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        AlgorithmParameterSpec spec = new RSAKeyGenParameterSpec(runtimeBits, exponent);
    }
}

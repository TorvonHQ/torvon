import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative06 {
    void run(String runtimeName) throws Exception {
        new RSAKeyGenParameterSpec(runtimeBits, RSAKeyGenParameterSpec.F4);
    }
}

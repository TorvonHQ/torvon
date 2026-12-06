import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // new RSAKeyGenParameterSpec(1024, RSAKeyGenParameterSpec.F4);
        String note = "new RSAKeyGenParameterSpec(1024, RSAKeyGenParameterSpec.F4);";
    }
}

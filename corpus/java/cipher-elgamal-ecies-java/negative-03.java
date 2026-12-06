import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // Cipher.getInstance("ElGamal/ECB/PKCS1Padding");
        String note = "Cipher.getInstance(\"ElGamal/ECB/PKCS1Padding\");";
    }
}

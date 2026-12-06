import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String ALG = "CustomVendor/CBC/PKCS5Padding";
    void run(String runtimeName, int runtimeBits) throws Exception {
        Cipher.getInstance(ALG);
    }
}

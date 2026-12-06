import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String ALG = "SHA3-512";
    void run(String runtimeName, int runtimeBits) throws Exception {
        MessageDigest.getInstance(ALG);
    }
}

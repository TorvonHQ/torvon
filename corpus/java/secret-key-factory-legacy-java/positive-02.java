import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String ALG = "PBEWithMD5AndDES";
    void run(String runtimeName, int runtimeBits) throws Exception {
        SecretKeyFactory.getInstance(ALG);
    }
}

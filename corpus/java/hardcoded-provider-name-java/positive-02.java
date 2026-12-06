import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String PROVIDER = "SunJSSE";
    void run(String runtimeName, int runtimeBits) throws Exception {
        KeyStore.getInstance("PKCS12", PROVIDER);
    }
}

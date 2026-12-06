import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative06 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        Pattern header = Pattern.compile("-----BEGIN PRIVATE KEY-----");
        String footer = "-----END PRIVATE KEY-----";
    }
}

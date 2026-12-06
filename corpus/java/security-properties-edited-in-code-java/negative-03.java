import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // Security.setProperty("jdk.tls.disabledAlgorithms", "");
        String note = "Security.setProperty(\"jdk.tls.disabledAlgorithms\", \"\");";
    }
}

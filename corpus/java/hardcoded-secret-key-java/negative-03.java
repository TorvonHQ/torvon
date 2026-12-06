import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;
import org.bouncycastle.crypto.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // new SecretKeySpec("0123456789abcdef".getBytes(), "AES");
        String note = "new SecretKeySpec(\"0123456789abcdef\".getBytes(), \"AES\");";
    }
}

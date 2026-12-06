import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // SecureRandom.getInstance("SHA1PRNG");
        String note = "SecureRandom.getInstance(\"SHA1PRNG\");";
    }
}

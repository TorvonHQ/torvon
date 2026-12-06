import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256");
        String note = "SecretKeyFactory.getInstance(\"PBKDF2WithHmacSHA256\");";
    }
}

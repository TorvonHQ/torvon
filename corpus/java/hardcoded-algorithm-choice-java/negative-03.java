import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // Signature.getInstance("SHA256withRSA");
        String note = "Signature.getInstance(\"SHA256withRSA\");";
    }
}

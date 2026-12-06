import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run() throws Exception {
        KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA");
        // generator.initialize(1024);
        String note = "generator.initialize(1024);";
    }
}

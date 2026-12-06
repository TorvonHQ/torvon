import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative05 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        String json = "{\"note\": \"files start with -----BEGIN RSA PRIVATE KEY----- and end with a footer\"}";
    }
}

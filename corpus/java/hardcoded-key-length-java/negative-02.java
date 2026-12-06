import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative02 {
    void run(Service service) throws Exception {
        KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA");
        service.init(2048);
    }
}

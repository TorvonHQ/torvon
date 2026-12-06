import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative02 {
    void run(SSLEngine engine) throws Exception {
        engine.setUseClientMode(true);
    }
}

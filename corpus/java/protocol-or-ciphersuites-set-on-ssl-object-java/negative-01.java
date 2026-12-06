import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative01 {
    void run(SSLEngine engine, String[] protocols) throws Exception {
        engine.setEnabledProtocols(protocols);
    }
}

import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive01 {
    void run(SSLEngine engine) throws Exception {
        engine.setEnabledProtocols(new String[] {"TLSv1.2"});
    }
}

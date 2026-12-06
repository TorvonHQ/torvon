import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    void run() throws Exception {
        SSLParameters parameters = new SSLParameters();
        parameters.setCipherSuites(new String[] {"TLS_AES_128_GCM_SHA256"});
    }
}

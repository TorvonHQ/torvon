import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final int BITS = 3072;
    void run(String runtimeName, int runtimeBits) throws Exception {
        new DHGenParameterSpec(BITS, 256);
    }
}

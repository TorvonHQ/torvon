import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive01 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        new DHGenParameterSpec(1024, 160);
    }
}

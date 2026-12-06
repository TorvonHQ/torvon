import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative02 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        AlgorithmParameterGenerator.getInstance(runtimeName);
    }
}

import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final String ALG = "GCM";
    void run(String runtimeName, int runtimeBits) throws Exception {
        AlgorithmParameterGenerator.getInstance(ALG);
    }
}

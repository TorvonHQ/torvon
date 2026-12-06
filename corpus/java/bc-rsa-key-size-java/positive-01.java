import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;
import org.bouncycastle.crypto.*;

class Positive01 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        new RSAKeyGenerationParameters(exponent, random, 1024, 80);
    }
}

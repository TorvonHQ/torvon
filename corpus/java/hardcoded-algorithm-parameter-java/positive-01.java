import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive01 {
    void run(BigInteger prime, BigInteger generator) throws Exception {
        AlgorithmParameterSpec spec = new DHParameterSpec(prime, generator, 2048);
    }
}

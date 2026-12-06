import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    void run(BigInteger prime, BigInteger generator) throws Exception {
        DHParameterSpec spec = new DHParameterSpec(prime, generator, 1024);
    }
}

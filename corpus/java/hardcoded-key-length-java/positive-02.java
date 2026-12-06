import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Positive02 {
    static final int BITS = 2048;
    void run(KeyGenerator generator) throws Exception {
        generator.init(BITS);
    }
}

import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative04 {
    void run(String runtimeName) throws Exception {
        new GCMParameterSpec(tag, this.iv);
    }
}

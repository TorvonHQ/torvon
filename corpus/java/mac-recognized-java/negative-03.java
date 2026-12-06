import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import javax.net.ssl.*;

class Negative03 {
    void run(String runtimeName, int runtimeBits) throws Exception {
        // Mac.getInstance("HmacSHA256");
        String note = "Mac.getInstance(\"HmacSHA256\");";
    }
}

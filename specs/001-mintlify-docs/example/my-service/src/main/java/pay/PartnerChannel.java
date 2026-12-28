package pay;

import java.security.GeneralSecurityException;
import java.security.PublicKey;
import javax.crypto.Cipher;

/** Encrypts a payment file for a partner. */
final class PartnerChannel {
    static byte[] seal(PublicKey partner, byte[] key) throws GeneralSecurityException {
        Cipher cipher = Cipher.getInstance("RSA/ECB/OAEPPadding");
        cipher.init(Cipher.ENCRYPT_MODE, partner);
        return cipher.doFinal(key);
    }
}

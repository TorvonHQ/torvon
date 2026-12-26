// The code of issue #55 and the acceptance cases of spec 009. Never compiled.
import java.security.KeyPairGenerator;
import java.security.MessageDigest;
import java.security.Signature;
import java.security.spec.RSAPublicKeySpec;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.spec.IvParameterSpec;
import javax.crypto.spec.PBEKeySpec;
import javax.crypto.spec.DHParameterSpec;

class Assets {
    void ciphers() throws Exception {
        Cipher.getInstance("RC4");
        Cipher.getInstance("AES/GCM/NoPadding");
        Cipher.getInstance("AES/CBC/PKCS5Padding");
        Cipher.getInstance("AES/XTS/NoPadding");
        Cipher.getInstance("ChaCha20-Poly1305");
        Cipher.getInstance("AES");
    }

    void rsaSmall() throws Exception {
        KeyPairGenerator g = KeyPairGenerator.getInstance("RSA");
        g.initialize(1024);
    }

    void rsaLarge() throws Exception {
        KeyPairGenerator g = KeyPairGenerator.getInstance("RSA");
        g.initialize(2048);
    }

    void elliptic() throws Exception {
        KeyPairGenerator g = KeyPairGenerator.getInstance("EC");
        g.initialize(256);
    }

    void symmetric() throws Exception {
        KeyGenerator k = KeyGenerator.getInstance("AES");
        k.init(128);
    }

    void fromParameter(KeyPairGenerator g, String name) throws Exception {
        g.initialize(1024);
        KeyPairGenerator other = KeyPairGenerator.getInstance(name);
        other.initialize(1024);
    }

    void parameters(byte[] iv, char[] pw, byte[] salt, java.math.BigInteger p) throws Exception {
        new IvParameterSpec(iv);
        new PBEKeySpec(pw, salt, 1000, 256);
        new RSAPublicKeySpec(p, p);
        new DHParameterSpec(p, p, 2048);
    }

    void names() throws Exception {
        MessageDigest.getInstance("SHA-1");
        MessageDigest.getInstance("SHA1");
        MessageDigest.getInstance("SHA-256");
        MessageDigest.getInstance("SHA3-256");
        MessageDigest.getInstance("SHA-512");
        MessageDigest.getInstance("SHA-512/256");
        Signature.getInstance("SHA1withRSA");
        Signature.getInstance("SHA1WithRSA");
    }
}

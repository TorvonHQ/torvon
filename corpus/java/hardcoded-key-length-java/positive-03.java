import java.security.KeyPairGenerator;

class Joined {
    void small() throws Exception {
        KeyPairGenerator g = KeyPairGenerator.getInstance("RSA");
        g.initialize(1024);
    }

    void given(KeyPairGenerator g) {
        g.initialize(1024);
    }
}

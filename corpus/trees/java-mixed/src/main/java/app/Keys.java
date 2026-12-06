package app;

import java.security.KeyPairGenerator;

public class Keys {
    public void create() throws Exception {
        KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA");
        generator.initialize(1024);
    }
}

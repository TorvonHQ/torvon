package app;

import java.security.KeyPairGenerator;

public class KeysTest {
    void weakOnPurpose(KeyPairGenerator generator) {
        generator.initialize(512);
    }
}

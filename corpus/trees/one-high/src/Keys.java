import java.security.KeyPairGenerator;

class Keys {
    void create(KeyPairGenerator generator) {
        generator.initialize(2048);
    }
}

class Negative01 {
    static class JcaContentSignerBuilder {
        JcaContentSignerBuilder(String label) {}
    }

    void run() {
        new JcaContentSignerBuilder("SHA256withRSA");
    }
}

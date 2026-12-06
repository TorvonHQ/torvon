public class PemLoader {
    // Loads a PEM file by stripping its markers. It holds no key.
    static final String BEGIN = "-----BEGIN PRIVATE KEY-----";
    static final String END = "-----END PRIVATE KEY-----";

    static String body(String pem) {
        return pem.replace(BEGIN, "").replace(END, "").trim();
    }
}

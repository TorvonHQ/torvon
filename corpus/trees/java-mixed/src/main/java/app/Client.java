package app;

import javax.net.ssl.SSLContext;

public class Client {
    public SSLContext context() throws Exception {
        return SSLContext.getInstance("TLSv1.2");
    }
}

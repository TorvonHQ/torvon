using System.Net.Security;

public class Suites
{
    // new CipherSuitesPolicy(new[] { TlsCipherSuite.TLS_AES_128_GCM_SHA256 }) was removed.
    /* the suites now come from the settings (CipherSuitesPolicy) */
    public CipherSuitesPolicy None => null;
}

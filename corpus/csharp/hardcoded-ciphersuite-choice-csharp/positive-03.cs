using System.Net.Security;

public class Suites
{
    public SslServerAuthenticationOptions Make() => new SslServerAuthenticationOptions
    {
        CipherSuitesPolicy = new CipherSuitesPolicy(
            new TlsCipherSuite[] { TlsCipherSuite.TLS_CHACHA20_POLY1305_SHA256 }),
    };
}

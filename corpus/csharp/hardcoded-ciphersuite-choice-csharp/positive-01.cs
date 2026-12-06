using System.Net.Security;

public class Suites
{
    public CipherSuitesPolicy Make() =>
        new CipherSuitesPolicy(new[] { TlsCipherSuite.TLS_AES_128_GCM_SHA256 });
}

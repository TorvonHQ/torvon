using System.Net.Security;

public class Notes
{
    public string Plain = "new CipherSuitesPolicy(new[] { TlsCipherSuite.TLS_AES_128_GCM_SHA256 })";
    public string Verbatim = @"CipherSuitesPolicy with TlsCipherSuite.TLS_AES_256_GCM_SHA384";
    public string Interpolated(string x) => $"{x} sets a CipherSuitesPolicy";
}

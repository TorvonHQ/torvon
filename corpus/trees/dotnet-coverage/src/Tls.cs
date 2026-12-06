using System.IO;
using System.Net.Http;
using System.Net.Security;
using System.Security.Authentication;

namespace Shop;

public class Tls
{
    public SslStream Wrap(Stream inner) => new SslStream(inner);

    public HttpClientHandler Legacy() => new HttpClientHandler { SslProtocols = SslProtocols.Tls11 };

    public void Connect(SslStream stream)
    {
        stream.AuthenticateAsClient("host", null, SslProtocols.Tls12, false);
    }

    public CipherSuitesPolicy Suites() =>
        new CipherSuitesPolicy(new[] { TlsCipherSuite.TLS_AES_128_GCM_SHA256 });
}

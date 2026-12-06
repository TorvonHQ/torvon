using System.Net.Http;
using System.Security.Authentication;

namespace Payments.Crypto;

public class Tls
{
    public HttpClientHandler Handler() => new HttpClientHandler { SslProtocols = SslProtocols.Tls11 };
}

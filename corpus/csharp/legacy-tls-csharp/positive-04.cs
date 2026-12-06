using System.Net.Security;
using System.Security.Authentication;

public class Options
{
    public SslClientAuthenticationOptions Make() =>
        new SslClientAuthenticationOptions { EnabledSslProtocols = SslProtocols.Default };
}

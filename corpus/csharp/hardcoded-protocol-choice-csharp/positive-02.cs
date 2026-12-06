using System.Net.Security;
using System.Security.Authentication;

public class Options
{
    public SslServerAuthenticationOptions Make() => new SslServerAuthenticationOptions
    {
        EnabledSslProtocols = SslProtocols.Tls12 | SslProtocols.Tls13,
    };
}

using System.Security.Authentication;

public class Options
{
    public SslProtocols Protocols => SslProtocols.Tls | SslProtocols.Tls12;
}

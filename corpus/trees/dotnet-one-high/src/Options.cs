using System.Security.Authentication;

namespace Hello;

public class Options
{
    public SslProtocols Protocols => SslProtocols.Tls11;
}

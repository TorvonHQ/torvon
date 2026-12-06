using System.Security.Authentication;

public class Notes
{
    public string Plain = "SslProtocols.Tls11";
    public string Verbatim = @"SecurityProtocolType.Ssl3";
    public string Interpolated(string x) => $"{x} must not use SslProtocols.Tls";
}

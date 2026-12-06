using System.Security.Authentication;

public class Notes
{
    public string Plain = "handler.SslProtocols = SslProtocols.Tls12";
    public string Verbatim = @"EnabledSslProtocols = SslProtocols.Tls13";
    public string Interpolated(string x) => $"{x}: SecurityProtocol = SecurityProtocolType.Tls12";
}

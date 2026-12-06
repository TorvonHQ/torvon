using System.Net.Security;

public class Notes
{
    public string Plain = "stream.AuthenticateAsClient(host, null, SslProtocols.Tls12, false)";
    public string Verbatim = @"AuthenticateAsServer(certificate, false, SslProtocols.Tls12, true)";
    public string Interpolated(string x) => $"{x} calls AuthenticateAsClient with SslProtocols.Tls12";
}

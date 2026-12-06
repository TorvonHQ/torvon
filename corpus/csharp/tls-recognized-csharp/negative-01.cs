using System.Net.Security;

public class Notes
{
    // new SslStream(inner) is created elsewhere; UseHttps is configured there too.
    public string Plain = "new SslStream(inner)";
    public string Verbatim = @"listen.UseHttps()";
}

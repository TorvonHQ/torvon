using System.Net;

public class Notes
{
    public string Plain = "ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12";
    public string Verbatim = @"ServicePointManager.SecurityProtocol |= x";
    public string Interpolated(string x) => $"{x} sets ServicePointManager.SecurityProtocol";
}

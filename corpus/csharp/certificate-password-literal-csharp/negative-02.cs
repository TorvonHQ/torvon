using System.Security.Cryptography.X509Certificates;

public class Notes
{
    // new X509Certificate2(path, "password") is no longer used.
    public string Plain = "new X509Certificate2(path, \"x\")";
    public string Verbatim = @"new X509Certificate2(path, ""x"")";
}

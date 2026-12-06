using System.Security.Cryptography;

public class Notes
{
    // ECCurve.NamedCurves.nistP256 was replaced by a curve read from the settings.
    public string Plain = "ECCurve.NamedCurves.nistP256";
    public string Verbatim = @"ECCurve.CreateFromFriendlyName(""nistP384"")";
}

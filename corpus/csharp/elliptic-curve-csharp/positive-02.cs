using System.Security.Cryptography;

public class Curves
{
    public ECCurve Named() => ECCurve.CreateFromFriendlyName("nistP384");

    public ECCurve ByOid() => ECCurve.CreateFromValue("1.2.840.10045.3.1.7");
}

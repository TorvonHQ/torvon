using System.Security.Cryptography;

public class Curves
{
    public ECCurve FromSettings(string name) => ECCurve.CreateFromFriendlyName(name.Trim());

    public ECCurve Pass(ECCurve curve) => curve;
}

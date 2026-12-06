using System.Security.Cryptography;

public class Curves
{
    public ECDsa Make() => ECDsa.Create(ECCurve.NamedCurves.nistP256);
}

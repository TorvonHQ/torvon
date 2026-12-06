using System.Security.Cryptography;

public class Choice
{
    private const string Algorithm = "SHA384";

    public HashAlgorithm Make() => HashAlgorithm.Create(Algorithm);
}

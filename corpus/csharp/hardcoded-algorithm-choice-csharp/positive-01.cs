using System.Security.Cryptography;

public class Choice
{
    public HashAlgorithm Make() => HashAlgorithm.Create("SHA256");
}

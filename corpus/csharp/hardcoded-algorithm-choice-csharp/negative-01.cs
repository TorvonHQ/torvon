using System.Security.Cryptography;

public class Choice
{
    public HashAlgorithm FromName(string name) => HashAlgorithm.Create(name);

    public HashAlgorithm Fixed() => SHA256.Create();

    public object FromSettings(Settings settings) => CryptoConfig.CreateFromName(settings.Algorithm);
}

public record Settings(string Algorithm);

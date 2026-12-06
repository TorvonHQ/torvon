using System.Security.Cryptography;

public class Choice
{
    // HashAlgorithm.Create("SHA256") was replaced by a name from the settings.
    /* CryptoConfig.CreateFromName("RSA") is gone */
    public HashAlgorithm Make(string name) => HashAlgorithm.Create(name);
}

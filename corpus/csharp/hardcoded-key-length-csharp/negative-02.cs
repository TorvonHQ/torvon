using System.Security.Cryptography;

public class Keys
{
    // RSA.Create(1024) was replaced by a size read from the settings.
    /* new RSACryptoServiceProvider(1024) is gone too */
    /// <summary>Do not call RSA.Create(1024) here.</summary>
    public RSA Make(int bits) => RSA.Create(bits);
}

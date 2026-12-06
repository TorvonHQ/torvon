using System.Security.Cryptography;

public class Hash
{
    // MD5.Create() and SHA1.Create() were removed in favour of SHA-256.
    /* new SHA1Managed() is gone */
    public HashAlgorithm Make() => SHA256.Create();
}

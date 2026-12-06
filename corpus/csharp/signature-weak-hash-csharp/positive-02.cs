using System.Security.Cryptography;

public class Verifier
{
    public bool Check(ECDsa key, byte[] hash, byte[] signature) =>
        key.VerifyHash(hash, signature) && key.VerifyData(hash, signature, HashAlgorithmName.MD5);
}

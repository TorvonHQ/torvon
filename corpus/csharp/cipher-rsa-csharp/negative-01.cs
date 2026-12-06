using System.Security.Cryptography;

public class Notes
{
    // rsa.Encrypt(data, RSAEncryptionPadding.Pkcs1) was removed.
    public string Plain = "rsa.Decrypt(data, RSAEncryptionPadding.OaepSHA1)";
    public string Verbatim = @"RSAEncryptionPadding.Pkcs1";
}

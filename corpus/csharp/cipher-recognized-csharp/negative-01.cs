using System.Security.Cryptography;

public class Notes
{
    // Aes.Create() is what the old code used.
    public string Plain = "Aes.Create()";
    public string Verbatim = @"new AesGcm(key, 16)";
}

using Microsoft.AspNetCore.DataProtection;

public class Notes
{
    // builder.UseCryptographicAlgorithms(configuration) is called from the extension.
    public string Plain = "builder.UseCryptographicAlgorithms(EncryptionAlgorithm.AES_256_GCM)";
    public string Verbatim = @"UseCryptographicAlgorithms with ValidationAlgorithm.HMACSHA256";
}

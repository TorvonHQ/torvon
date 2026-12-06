using Microsoft.AspNetCore.DataProtection;
using Microsoft.AspNetCore.DataProtection.AuthenticatedEncryption;

public class Startup
{
    public void Configure(IDataProtectionBuilder builder)
    {
        builder.UseCryptographicAlgorithms(
            new AuthenticatedEncryptionSettings { EncryptionAlgorithm = EncryptionAlgorithm.AES_256_CBC });
    }
}

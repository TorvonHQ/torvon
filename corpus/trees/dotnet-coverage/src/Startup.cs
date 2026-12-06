using System.Net;
using Microsoft.AspNetCore.DataProtection;
using Microsoft.AspNetCore.DataProtection.AuthenticatedEncryption;
using Microsoft.AspNetCore.DataProtection.AuthenticatedEncryption.ConfigurationModel;

namespace Shop
{
    public class Startup
    {
        public void ConfigureServices(IDataProtectionBuilder builder)
        {
            ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
            builder.UseCryptographicAlgorithms(new AuthenticatedEncryptorConfiguration
            {
                EncryptionAlgorithm = EncryptionAlgorithm.AES_256_GCM,
                ValidationAlgorithm = ValidationAlgorithm.HMACSHA256,
            });
            builder.ProtectKeysWithCertificate("thumbprint");
        }
    }
}

using Microsoft.IdentityModel.Tokens;

namespace Payments.Crypto;

public class Token
{
    public SigningCredentials Credentials(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.RsaSha256);
}

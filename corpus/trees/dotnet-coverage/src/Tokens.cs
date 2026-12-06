using Microsoft.IdentityModel.Tokens;

namespace Shop;

public class Tokens
{
    public SigningCredentials Asymmetric(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.RsaSha256);

    public SigningCredentials Symmetric(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.HmacSha256);
}

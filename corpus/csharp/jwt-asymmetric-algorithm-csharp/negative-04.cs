using Microsoft.IdentityModel.Tokens;

public class Tokens
{
    public SigningCredentials Make(SecurityKey key, string algorithm) =>
        new SigningCredentials(key, algorithm);
}

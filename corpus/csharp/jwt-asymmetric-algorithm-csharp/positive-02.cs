using Microsoft.IdentityModel.Tokens;

public class Tokens
{
    public SigningCredentials Make(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.EcdsaSha384);

    public SigningCredentials Pss(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.RsaSsaPssSha256);
}

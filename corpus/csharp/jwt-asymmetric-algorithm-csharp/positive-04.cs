using Microsoft.IdentityModel.Tokens;

public class Validation
{
    public TokenValidationParameters Make() => new TokenValidationParameters
    {
        ValidAlgorithms = new[] { SecurityAlgorithms.RsaSha512 },
    };
}

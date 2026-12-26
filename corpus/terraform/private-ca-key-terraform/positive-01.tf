resource "aws_acmpca_certificate_authority" "rsa" {
  certificate_authority_configuration {
    key_algorithm = "RSA_4096"
    signing_algorithm = "SHA512WITHRSA"
  }
}

resource "aws_acmpca_certificate_authority" "ec" {
  certificate_authority_configuration {
    key_algorithm = "EC_secp384r1"
    signing_algorithm = "SHA512WITHRSA"
  }
}

resource "aws_acmpca_certificate_authority" "sm2" {
  certificate_authority_configuration {
    key_algorithm = "SM2"
    signing_algorithm = "SHA512WITHRSA"
  }
}

resource "aws_acm_certificate" "rsa" {
  key_algorithm = "RSA_2048"
}

resource "aws_acm_certificate" "ec" {
  key_algorithm = "EC_prime256v1"
}

resource "aws_acm_certificate" "p384" {
  key_algorithm = "EC_secp384r1"
}

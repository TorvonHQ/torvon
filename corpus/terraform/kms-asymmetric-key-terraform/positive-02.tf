resource "aws_kms_key" "p256" {
  customer_master_key_spec = "ECC_NIST_P256"
  key_usage = "SIGN_VERIFY"
}

resource "aws_kms_key" "p384" {
  customer_master_key_spec = "ECC_NIST_P384"
  key_usage = "KEY_AGREEMENT"
}

resource "aws_kms_key" "k1" {
  customer_master_key_spec = "ECC_SECG_P256K1"
  key_usage = "SIGN_VERIFY"
}

resource "aws_kms_key" "ed" {
  customer_master_key_spec = "ECC_NIST_EDWARDS25519"
  key_usage = "SIGN_VERIFY"
}

resource "aws_kms_key" "nousage" {
  customer_master_key_spec = "ECC_NIST_P521"
}

resource "aws_kms_key" "sm2" {
  customer_master_key_spec = "SM2"
}

resource "aws_kms_external_key" "imported" {
  key_spec = "RSA_2048"
  key_usage = "SIGN_VERIFY"
}

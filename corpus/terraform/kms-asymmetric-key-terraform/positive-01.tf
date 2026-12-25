resource "aws_kms_key" "sign" {
  customer_master_key_spec = "RSA_2048"
  key_usage = "SIGN_VERIFY"
}

resource "aws_kms_key" "seal" {
  customer_master_key_spec = "RSA_3072"
  key_usage = "ENCRYPT_DECRYPT"
}

resource "aws_kms_key" "plain" {
  customer_master_key_spec = "RSA_4096"
}

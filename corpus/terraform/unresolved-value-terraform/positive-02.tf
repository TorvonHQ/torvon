resource "aws_kms_key" "unknown" {
  customer_master_key_spec = "RSA_2048_FUTURE"
}

resource "aws_kms_external_key" "imported" {
  key_spec = "ML_DSA_87"
  key_usage = "SIGN_VERIFY"
}

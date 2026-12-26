resource "aws_kms_key" "dsa" {
  customer_master_key_spec = "ML_DSA_65"
  key_usage = "SIGN_VERIFY"
}

resource "aws_kms_key" "kem" {
  customer_master_key_spec = "ML_KEM_768"
  key_usage = "ENCAPSULATE_DECAPSULATE"
}

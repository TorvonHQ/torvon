resource "aws_iam_server_certificate" "example" {
  private_key = <<EOF
-----BEGIN RSA PRIVATE KEY-----
AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
-----END RSA PRIVATE KEY-----
EOF
}

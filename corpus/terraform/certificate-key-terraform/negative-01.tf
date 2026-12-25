resource "aws_acm_certificate" "imported" {
  certificate_body = file("cert.pem")
  private_key = file("key.pem")
}

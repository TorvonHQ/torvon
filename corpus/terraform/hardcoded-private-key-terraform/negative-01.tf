resource "aws_iam_server_certificate" "example" {
  private_key = file("server.key")
}

locals {
  begin_marker = "-----BEGIN PRIVATE KEY-----"
  body         = replace(var.pem, "-----BEGIN PRIVATE KEY-----", "")
}

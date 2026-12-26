resource "tls_private_key" "ec" {
  algorithm = "ECDSA"
  ecdsa_curve = "P384"
}

resource "tls_private_key" "ec_default" {
  algorithm = "ECDSA"
}

resource "tls_private_key" "ed" {
  algorithm = "ED25519"
}

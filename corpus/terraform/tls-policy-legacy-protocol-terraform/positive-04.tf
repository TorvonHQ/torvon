resource "aws_cloudfront_distribution" "a" {
  viewer_certificate {
    ssl_support_method = "sni-only"
  }
}

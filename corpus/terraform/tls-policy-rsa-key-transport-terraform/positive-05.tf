resource "aws_cloudfront_distribution" "a" {
  viewer_certificate {
    cloudfront_default_certificate = true
  }
}

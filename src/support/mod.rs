use laravel::http::Request;

/// Body mentah yang persis seperti dikirim klien, untuk verifikasi tanda tangan webhook.
pub fn raw_body(request: &Request) -> String {
    request
        .content()
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default()
}

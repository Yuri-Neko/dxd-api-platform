use crate::douyin::{
    DownloaderError, LoveTikDownloadData, download_via_lovetik, is_valid_tiktok_url,
};

pub async fn download_tiktok(url: &str) -> Result<LoveTikDownloadData, DownloaderError> {
    let trimmed = url.trim();
    if !is_valid_tiktok_url(trimmed) {
        return Err(DownloaderError {
            code: "invalid_url",
            message: "URL harus berupa tautan TikTok http(s) yang valid.".to_string(),
        });
    }
    download_via_lovetik(trimmed).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tiktok_only_urls() {
        assert!(is_valid_tiktok_url(
            "https://www.tiktok.com/@nemuririi/video/7377496474835291410"
        ));
        assert!(is_valid_tiktok_url("https://vt.tiktok.com/ZSjXNEnbC/"));
        assert!(!is_valid_tiktok_url(
            "https://www.douyin.com/video/7256984651137289483"
        ));
        assert!(!is_valid_tiktok_url("https://example.com/video/123"));
    }
}

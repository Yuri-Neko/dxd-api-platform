use reqwest::{
    Client,
    header::{
        ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, HeaderMap, HeaderValue, ORIGIN, REFERER, USER_AGENT,
    },
};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

const LOVETIK_API_URL: &str = "https://lovetik.app/api/ajaxSearch";
const EDGE_DESKTOP_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36 Edg/132.0.0.0";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadOption {
    pub quality: String,
    #[serde(rename = "type")]
    pub media_type: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoveTikDownloadData {
    pub title: String,
    pub thumbnail: Option<String>,
    pub downloads: Vec<DownloadOption>,
    pub video: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloaderError {
    pub code: &'static str,
    pub message: String,
}

pub fn is_valid_douyin_url(input: &str) -> bool {
    check_allowed_hosts(input, &["douyin.com", "iesdouyin.com"])
}

pub fn is_valid_tiktok_url(input: &str) -> bool {
    check_allowed_hosts(input, &["tiktok.com"])
}

pub fn is_valid_douyin_or_tiktok_url(input: &str) -> bool {
    check_allowed_hosts(input, &["douyin.com", "iesdouyin.com", "tiktok.com"])
}

fn check_allowed_hosts(input: &str, allowed_domains: &[&str]) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > 1000 || trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    let Ok(parsed) = reqwest::Url::parse(trimmed) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let host_lower = host.to_ascii_lowercase();
    allowed_domains
        .iter()
        .any(|domain| host_lower == *domain || host_lower.ends_with(&format!(".{domain}")))
}

fn build_lovetik_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.9"));
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/x-www-form-urlencoded; charset=UTF-8"),
    );
    headers.insert(ORIGIN, HeaderValue::from_static("https://lovetik.app"));
    headers.insert(REFERER, HeaderValue::from_static("https://lovetik.app/en"));
    headers.insert("priority", HeaderValue::from_static("u=1, i"));
    headers.insert(
        "sec-ch-ua",
        HeaderValue::from_static(
            "\"Not A(Brand\";v=\"8\", \"Chromium\";v=\"132\", \"Microsoft Edge\";v=\"132\"",
        ),
    );
    headers.insert("sec-ch-ua-mobile", HeaderValue::from_static("?0"));
    headers.insert(
        "sec-ch-ua-platform",
        HeaderValue::from_static("\"Windows\""),
    );
    headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
    headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
    headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
    headers.insert(USER_AGENT, HeaderValue::from_static(EDGE_DESKTOP_UA));
    headers.insert(
        "x-requested-with",
        HeaderValue::from_static("XMLHttpRequest"),
    );
    headers
}

/// Parses HTML returned inside `lovetik.app/api/ajaxSearch`'s `data` field.
/// Uses an HTML5 parser (`scraper`) so HTML entities (e.g., `&amp;` in URLs, emoji entities in titles)
/// are cleanly decoded.
pub fn parse_lovetik_html(html: &str) -> Result<LoveTikDownloadData, DownloaderError> {
    let fragment = Html::parse_fragment(html);

    let title = Selector::parse("h3")
        .ok()
        .and_then(|sel| fragment.select(&sel).next())
        .map(|el| el.text().collect::<String>().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Untitled Video".to_string());

    let thumbnail = Selector::parse("img[src]")
        .ok()
        .and_then(|sel| fragment.select(&sel).next())
        .and_then(|el| el.value().attr("src"))
        .map(str::trim)
        .filter(|s| s.starts_with("http://") || s.starts_with("https://"))
        .map(str::to_string);

    let mut downloads = Vec::new();
    let mut video = Vec::new();
    let mut audio: Option<String> = None;
    let mut seen_urls = std::collections::HashSet::new();

    if let Ok(a_sel) = Selector::parse("a[href]") {
        for el in fragment.select(&a_sel) {
            let Some(href) = el.value().attr("href").map(str::trim) else {
                continue;
            };
            if !(href.starts_with("http://") || href.starts_with("https://")) {
                continue;
            }
            if !seen_urls.insert(href.to_string()) {
                continue;
            }

            let raw_label = el
                .text()
                .collect::<String>()
                .replace('\u{00a0}', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            let cleaned_label = raw_label
                .strip_prefix("Download ")
                .or_else(|| raw_label.strip_prefix("download "))
                .unwrap_or(&raw_label)
                .trim()
                .to_string();

            let quality = if cleaned_label.is_empty() {
                format!("Version {}", downloads.len() + 1)
            } else {
                cleaned_label
            };

            let lower_q = quality.to_ascii_lowercase();
            let is_audio = lower_q.contains("mp3") || lower_q.contains("audio");
            let media_type = if is_audio {
                "audio".to_string()
            } else {
                "video".to_string()
            };

            if is_audio {
                if audio.is_none() {
                    audio = Some(href.to_string());
                }
            } else {
                video.push(href.to_string());
            }

            downloads.push(DownloadOption {
                quality,
                media_type,
                url: href.to_string(),
            });
        }
    }

    if downloads.is_empty() {
        return Err(DownloaderError {
            code: "no_downloads",
            message: "Tautan unduhan tidak ditemukan untuk URL tersebut.".to_string(),
        });
    }

    Ok(LoveTikDownloadData {
        title,
        thumbnail,
        downloads,
        video,
        audio,
    })
}

/// Fetches video/audio metadata and direct download URLs from `lovetik.app/api/ajaxSearch`
/// (supports both Douyin and TikTok URLs).
pub async fn download_via_lovetik(url: &str) -> Result<LoveTikDownloadData, DownloaderError> {
    let client = Client::builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| DownloaderError {
            code: "client_error",
            message: format!("Gagal membuat HTTP client: {e}"),
        })?;

    let mut resp = client
        .post(LOVETIK_API_URL)
        .headers(build_lovetik_headers())
        .form(&[("q", url), ("lang", "en")])
        .send()
        .await
        .map_err(|e| DownloaderError {
            code: "fetch_fail",
            message: format!("Gagal menghubungi layanan downloader: {e}"),
        })?;

    if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        tokio::time::sleep(Duration::from_millis(900)).await;
        resp = client
            .post(LOVETIK_API_URL)
            .headers(build_lovetik_headers())
            .form(&[("q", url), ("lang", "en")])
            .send()
            .await
            .map_err(|e| DownloaderError {
                code: "fetch_fail",
                message: format!("Gagal menghubungi layanan downloader: {e}"),
            })?;
    }

    if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(DownloaderError {
            code: "upstream_rate_limited",
            message: "Layanan downloader sedang sibuk (429). Silakan coba lagi beberapa saat."
                .to_string(),
        });
    }

    if !resp.status().is_success() {
        return Err(DownloaderError {
            code: "upstream_status",
            message: format!(
                "Layanan downloader mengembalikan status HTTP {}.",
                resp.status()
            ),
        });
    }

    let json: Value = resp.json().await.map_err(|e| DownloaderError {
        code: "parse_error",
        message: format!("Gagal membaca respons JSON dari downloader: {e}"),
    })?;

    let status_str = json.get("status").and_then(Value::as_str).unwrap_or("");
    if status_str != "ok" {
        let msg = json
            .get("mess")
            .and_then(Value::as_str)
            .filter(|m| !m.trim().is_empty())
            .unwrap_or("Gagal mengambil informasi video. Periksa kembali URL dan coba lagi.");
        return Err(DownloaderError {
            code: "upstream_error",
            message: msg.to_string(),
        });
    }

    let html = json
        .get("data")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| DownloaderError {
            code: "empty_data",
            message: "Data video tidak tersedia dari layanan downloader.".to_string(),
        })?;

    parse_lovetik_html(html)
}

pub async fn download_douyin(url: &str) -> Result<LoveTikDownloadData, DownloaderError> {
    let trimmed = url.trim();
    if !is_valid_douyin_or_tiktok_url(trimmed) {
        return Err(DownloaderError {
            code: "invalid_url",
            message: "Format URL Douyin/TikTok tidak valid.".to_string(),
        });
    }
    download_via_lovetik(trimmed).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_douyin_and_tiktok_urls() {
        assert!(is_valid_douyin_url(
            "https://www.douyin.com/video/7256984651137289483"
        ));
        assert!(is_valid_douyin_url("https://v.douyin.com/iRNBhojb/"));
        assert!(is_valid_douyin_or_tiktok_url(
            "https://www.tiktok.com/@nemuririi/video/7377496474835291410"
        ));
        assert!(is_valid_douyin_or_tiktok_url(
            "https://vt.tiktok.com/ZSjXNEnbC/"
        ));
        assert!(!is_valid_douyin_or_tiktok_url(
            "https://example.com/video/1"
        ));
        assert!(!is_valid_douyin_or_tiktok_url("file:///etc/passwd"));
        assert!(!is_valid_douyin_or_tiktok_url(""));
    }

    #[test]
    fn parses_lovetik_html_and_decodes_entities() {
        let sample_html = r#"
            <div class="thumbnail">
              <img src="https://p19.tiktokcdn-us.com/thumb.webp?a=1&amp;b=2" />
              <h3>oh no desu wa &#x1F630;#fyp</h3>
            </div>
            <div class="dl-action">
              <a href="https://dl.snapcdn.app/get?token=abc1">Download MP4 [1]</a>
              <a href="https://v19.tiktokcdn-us.com/direct.mp4">Download MP4 [2]</a>
              <a href="https://dl.snapcdn.app/get?token=hd1">Download MP4 HD</a>
              <a href="https://dl.snapcdn.app/get?token=mp31">Download MP3&nbsp;&nbsp;</a>
              <a href="/">Download more videos</a>
            </div>
        "#;

        let parsed = parse_lovetik_html(sample_html).expect("parse lovetik html");
        assert_eq!(parsed.title, "oh no desu wa 😰#fyp");
        assert_eq!(
            parsed.thumbnail.as_deref(),
            Some("https://p19.tiktokcdn-us.com/thumb.webp?a=1&b=2")
        );
        assert_eq!(parsed.downloads.len(), 4);
        assert_eq!(parsed.downloads[0].quality, "MP4 [1]");
        assert_eq!(parsed.downloads[0].media_type, "video");
        assert_eq!(parsed.downloads[2].quality, "MP4 HD");
        assert_eq!(parsed.downloads[3].quality, "MP3");
        assert_eq!(parsed.downloads[3].media_type, "audio");
        assert_eq!(parsed.video.len(), 3);
        assert_eq!(
            parsed.audio.as_deref(),
            Some("https://dl.snapcdn.app/get?token=mp31")
        );
    }
}

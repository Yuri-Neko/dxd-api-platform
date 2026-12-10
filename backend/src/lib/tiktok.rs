use base64::{Engine as _, engine::general_purpose};
use regex::Regex;
use reqwest::{
    Client,
    header::{
        ACCEPT, ACCEPT_LANGUAGE, CACHE_CONTROL, CONNECTION, CONTENT_TYPE, COOKIE, HeaderMap,
        HeaderValue, LOCATION, ORIGIN, REFERER, SET_COOKIE, UPGRADE_INSECURE_REQUESTS, USER_AGENT,
    },
    redirect::Policy,
};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

const GENERIC_DESKTOP_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const MOBILE_ANDROID_UA: &str = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Mobile Safari/537.36";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TikTokStats {
    pub like_count: i64,
    pub play_count: i64,
    pub comment_count: i64,
    pub share_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TikTokMetadata {
    pub stats: TikTokStats,
    pub title: String,
    pub description: String,
    pub hashtags: Vec<String>,
    pub location_created: Option<String>,
    pub suggested_words: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TikTokDownloadLinks {
    pub video: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TikTokResultData {
    pub metadata: TikTokMetadata,
    pub download: TikTokDownloadLinks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TikTokScrapeSuccess {
    pub success: bool,
    pub data: TikTokResultData,
    pub post_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TikTokScrapeError {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

struct ParsedMusicalDownResult {
    video_links: Vec<String>,
    audio_link: Option<String>,
    photo_links: Vec<String>,
    slide_data: Option<String>,
}

pub struct TikTokScraper {
    generic_user_agent: String,
    debug: bool,
}

impl Default for TikTokScraper {
    fn default() -> Self {
        Self::new(false)
    }
}

impl TikTokScraper {
    pub fn new(debug: bool) -> Self {
        Self {
            generic_user_agent: GENERIC_DESKTOP_UA.to_string(),
            debug,
        }
    }

    fn log(&self, message: &str) {
        if self.debug {
            tracing::debug!("[TikTokScraper] {message}");
        }
    }

    async fn shortener(&self, url: String) -> String {
        url
    }

    pub fn decode_jwt(token: &str) -> Option<Value> {
        let payload_b64 = token.split('.').nth(1)?;
        let decoded_bytes = general_purpose::URL_SAFE_NO_PAD
            .decode(payload_b64)
            .or_else(|_| {
                let mut padded = payload_b64.replace('-', "+").replace('_', "/");
                let rem = padded.len() % 4;
                if rem != 0 {
                    padded.push_str(&"=".repeat(4 - rem));
                }
                general_purpose::STANDARD.decode(&padded)
            })
            .ok()?;

        serde_json::from_slice::<Value>(&decoded_bytes).ok()
    }

    fn extract_token_from_href(href: &str) -> Option<&str> {
        let after = href.split("token=").nth(1)?;
        Some(after.split('&').next().unwrap_or(after))
    }

    fn desktop_headers(&self) -> Result<HeaderMap, String> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.generic_user_agent).map_err(|e| e.to_string())?,
        );
        headers.insert(
            ACCEPT,
            HeaderValue::from_static(
                "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8",
            ),
        );
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("max-age=0"));
        headers.insert(CONNECTION, HeaderValue::from_static("keep-alive"));
        headers.insert(UPGRADE_INSECURE_REQUESTS, HeaderValue::from_static("1"));
        headers.insert(
            "sec-ch-ua",
            HeaderValue::from_static("\"Chromium\";v=\"124\", \"Not A(Brand\";v=\"99\""),
        );
        headers.insert("sec-ch-ua-mobile", HeaderValue::from_static("?0"));
        headers.insert(
            "sec-ch-ua-platform",
            HeaderValue::from_static("\"Windows\""),
        );
        Ok(headers)
    }

    fn musicaldown_headers(
        referer: &'static str,
        extra_cookie: Option<&str>,
    ) -> Result<HeaderMap, String> {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(MOBILE_ANDROID_UA));
        headers.insert(
            ACCEPT,
            HeaderValue::from_static(
                "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7",
            ),
        );
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("max-age=0"));
        headers.insert(REFERER, HeaderValue::from_static(referer));
        headers.insert(
            "sec-ch-ua",
            HeaderValue::from_static("\"Not A(Brand\";v=\"8\", \"Chromium\";v=\"132\""),
        );
        headers.insert("sec-ch-ua-mobile", HeaderValue::from_static("?1"));
        headers.insert(
            "sec-ch-ua-platform",
            HeaderValue::from_static("\"Android\""),
        );
        headers.insert("sec-fetch-dest", HeaderValue::from_static("document"));
        headers.insert("sec-fetch-mode", HeaderValue::from_static("navigate"));
        headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
        headers.insert("sec-fetch-user", HeaderValue::from_static("?1"));
        headers.insert(UPGRADE_INSECURE_REQUESTS, HeaderValue::from_static("1"));
        if let Some(cookie) = extra_cookie
            && !cookie.is_empty()
        {
            headers.insert(
                COOKIE,
                HeaderValue::from_str(cookie).map_err(|e| format!("Invalid cookie header: {e}"))?,
            );
        }
        Ok(headers)
    }

    async fn get_initial_client(&self) -> Result<(Client, HeaderMap), String> {
        let client = Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_secs(20))
            .redirect(Policy::limited(10))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

        let headers = self.desktop_headers()?;
        let _ = client
            .get("https://www.tiktok.com/")
            .headers(headers.clone())
            .send()
            .await
            .map_err(|e| format!("Failed to fetch initial TikTok cookies: {e}"))?;

        Ok((client, headers))
    }

    pub fn parse_musicaldown_form(html: &str) -> Result<(String, String, String, String), String> {
        let document = Html::parse_document(html);

        let link_sel = Selector::parse("#link_url").map_err(|e| e.to_string())?;
        let url_name = document
            .select(&link_sel)
            .next()
            .and_then(|el| el.value().attr("name"))
            .map(str::to_string);

        let hidden_sel =
            Selector::parse("#submit-form input[type=hidden]").map_err(|e| e.to_string())?;
        let mut hidden_inputs = document.select(&hidden_sel);

        let token_el = hidden_inputs.next();
        let verify_el = hidden_inputs.next();

        let token_name = token_el
            .and_then(|el| el.value().attr("name"))
            .map(str::to_string);
        let token_val = token_el
            .and_then(|el| el.value().attr("value"))
            .map(str::to_string);
        let verify_val = verify_el
            .and_then(|el| el.value().attr("value"))
            .map(str::to_string);

        match (url_name, token_name, token_val, verify_val) {
            (Some(u), Some(tn), Some(tv), Some(v))
                if !u.is_empty() && !tn.is_empty() && !tv.is_empty() && !v.is_empty() =>
            {
                Ok((u, tn, tv, v))
            }
            _ => Err("Failed to extract form data from musicaldown.com".to_string()),
        }
    }

    pub async fn get_download_links(&self, url: &str) -> Result<TikTokDownloadLinks, String> {
        self.log(&format!("Fetching download links for URL: {url}"));

        let client = Client::builder()
            .timeout(Duration::from_secs(25))
            .redirect(Policy::limited(10))
            .build()
            .map_err(|e| format!("Failed to build MusicalDown client: {e}"))?;

        let init_headers = Self::musicaldown_headers("https://musicaldown.com/download", None)?;
        let resp = client
            .get("https://musicaldown.com/en")
            .headers(init_headers)
            .send()
            .await
            .map_err(|e| format!("Failed to request musicaldown.com/en: {e}"))?;

        let cookie_header = resp
            .headers()
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .map(|c| c.split(';').next().unwrap_or(c).trim())
            .filter(|c| !c.is_empty())
            .collect::<Vec<_>>()
            .join("; ");

        let init_html = resp
            .text()
            .await
            .map_err(|e| format!("Failed to read musicaldown.com HTML: {e}"))?;

        let (url_name, token_name, token_val, verify_val) =
            Self::parse_musicaldown_form(&init_html)?;

        let form_fields = vec![
            (url_name, url.to_string()),
            (token_name, token_val),
            ("verify".to_string(), verify_val),
        ];

        let mut post_headers =
            Self::musicaldown_headers("https://musicaldown.com/en", Some(&cookie_header))?;
        post_headers.insert(ORIGIN, HeaderValue::from_static("https://musicaldown.com"));
        post_headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );

        let post_resp = client
            .post("https://musicaldown.com/download")
            .headers(post_headers)
            .form(&form_fields)
            .send()
            .await
            .map_err(|e| format!("Failed to post to musicaldown.com/download: {e}"))?;

        let download_html = post_resp
            .text()
            .await
            .map_err(|e| format!("Failed to read musicaldown download HTML: {e}"))?;

        let mut parsed = Self::parse_musicaldown_result(&download_html)?;

        let mut shortened_videos = Vec::with_capacity(parsed.video_links.len());
        for v in parsed.video_links.drain(..) {
            shortened_videos.push(self.shortener(v).await);
        }

        let audio = match parsed.audio_link.take() {
            Some(a) => Some(self.shortener(a).await),
            None => None,
        };

        let photo = if !parsed.photo_links.is_empty() {
            let mut out = Vec::with_capacity(parsed.photo_links.len());
            for img in parsed.photo_links {
                out.push(self.shortener(img).await);
            }
            Some(out)
        } else {
            None
        };

        let mut result = TikTokDownloadLinks {
            video: shortened_videos,
            audio,
            photo,
        };

        if let Some(slide_data) = parsed.slide_data {
            let mut slide_headers = HeaderMap::new();
            slide_headers.insert(USER_AGENT, HeaderValue::from_static(MOBILE_ANDROID_UA));
            slide_headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
            slide_headers.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/x-www-form-urlencoded"),
            );
            slide_headers.insert(ORIGIN, HeaderValue::from_static("https://musicaldown.com"));
            slide_headers.insert(
                REFERER,
                HeaderValue::from_static("https://musicaldown.com/photo/download"),
            );

            if let Ok(slide_resp) = client
                .post("https://render.muscdn.app/slider")
                .headers(slide_headers)
                .form(&[("data", slide_data)])
                .send()
                .await
                && let Ok(slide_json) = slide_resp.json::<Value>().await
                && slide_json
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                && let Some(slide_url) = slide_json.get("url").and_then(Value::as_str)
            {
                result.video = vec![self.shortener(slide_url.to_string()).await];
            }
        }

        Ok(result)
    }

    fn parse_musicaldown_result(html: &str) -> Result<ParsedMusicalDownResult, String> {
        let document = Html::parse_document(html);

        let extract_event_href = |event: &str| -> Option<String> {
            let selector_str = format!("a[data-event=\"{event}\"]");
            let sel = Selector::parse(&selector_str).ok()?;
            document
                .select(&sel)
                .next()
                .and_then(|el| el.value().attr("href"))
                .map(str::to_string)
        };

        let mut video_links = Vec::new();
        for event in [
            "hd_download_click",
            "mp4_download_click",
            "watermark_download_click",
        ] {
            if let Some(href) = extract_event_href(event)
                && let Some(token) = Self::extract_token_from_href(&href)
                && let Some(decoded) = Self::decode_jwt(token)
                && let Some(video_url) = decoded.get("url").and_then(Value::as_str)
                && !video_url.is_empty()
            {
                video_links.push(video_url.to_string());
            }
        }

        let mut audio_link = None;
        if let Some(href) = extract_event_href("mp3_download_click")
            && let Some(token) = Self::extract_token_from_href(&href)
            && let Some(decoded) = Self::decode_jwt(token)
            && let Some(audio_url) = decoded
                .get("url")
                .or_else(|| decoded.get("mp3"))
                .and_then(Value::as_str)
            && !audio_url.is_empty()
        {
            audio_link = Some(audio_url.to_string());
        }

        let mut photo_links = Vec::new();
        if let Ok(photo_sel) = Selector::parse(".card-action.center > a") {
            for elem in document.select(&photo_sel) {
                if let Some(href) = elem.value().attr("href")
                    && let Some(token) = Self::extract_token_from_href(href)
                    && let Some(decoded) = Self::decode_jwt(token)
                    && let Some(cover) = decoded.get("cover").and_then(Value::as_str)
                    && !cover.is_empty()
                {
                    photo_links.push(cover.to_string());
                }
            }
        }

        let mut slide_data = None;
        if let Ok(slide_sel) = Selector::parse("#SlideButton")
            && let Some(slide_el) = document.select(&slide_sel).next()
            && let Some(parent) = slide_el.parent()
            && let Some(parent_el) = scraper::ElementRef::wrap(parent)
            && let Ok(script_sel) = Selector::parse("script")
        {
            let script_text: String = parent_el
                .select(&script_sel)
                .map(|s| s.text().collect::<String>())
                .collect();
            if let Ok(re) = Regex::new(r#"data:\s*['"]([^'"]+)['"]"#)
                && let Some(caps) = re.captures(&script_text)
                && let Some(m) = caps.get(1)
            {
                slide_data = Some(m.as_str().to_string());
            }
        }

        Ok(ParsedMusicalDownResult {
            video_links,
            audio_link,
            photo_links,
            slide_data,
        })
    }

    pub fn parse_rehydration_metadata(
        html: &str,
    ) -> Result<(String, TikTokMetadata), TikTokScrapeError> {
        let json_str = {
            let document = Html::parse_document(html);
            let script_sel = Selector::parse("script#__UNIVERSAL_DATA_FOR_REHYDRATION__").ok();
            let extracted = script_sel.and_then(|sel| {
                document
                    .select(&sel)
                    .next()
                    .map(|el| el.text().collect::<String>())
            });
            match extracted {
                Some(s) if !s.trim().is_empty() => s,
                _ => {
                    let marker = r#"<script id="__UNIVERSAL_DATA_FOR_REHYDRATION__" type="application/json">"#;
                    let Some(after) = html.split(marker).nth(1) else {
                        return Err(TikTokScrapeError {
                            error: "content.data_not_found".to_string(),
                            message: Some(
                                "Universal rehydration data not found in TikTok HTML".to_string(),
                            ),
                        });
                    };
                    after.split("</script>").next().unwrap_or("").to_string()
                }
            }
        };

        let data: Value = serde_json::from_str(&json_str).map_err(|e| TikTokScrapeError {
            error: "content.parse_error".to_string(),
            message: Some(format!("Failed to parse TikTok JSON payload: {e}")),
        })?;

        let video_detail = data
            .get("__DEFAULT_SCOPE__")
            .and_then(|s| s.get("webapp.video-detail"))
            .ok_or_else(|| TikTokScrapeError {
                error: "content.detail_not_found".to_string(),
                message: Some("Video detail block not found in TikTok payload".to_string()),
            })?;

        if let Some(status_msg) = video_detail.get("statusMsg").and_then(Value::as_str)
            && !status_msg.trim().is_empty()
        {
            return Err(TikTokScrapeError {
                error: "content.post.unavailable".to_string(),
                message: Some(status_msg.to_string()),
            });
        }

        let item = video_detail
            .get("itemInfo")
            .and_then(|i| i.get("itemStruct"))
            .ok_or_else(|| TikTokScrapeError {
                error: "content.detail_not_found".to_string(),
                message: Some("itemStruct not found in video detail".to_string()),
            })?;

        let post_id = item
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let stats_obj = item.get("stats");
        let stats = TikTokStats {
            like_count: read_i64(stats_obj.and_then(|s| s.get("diggCount"))),
            play_count: read_i64(stats_obj.and_then(|s| s.get("playCount"))),
            comment_count: read_i64(stats_obj.and_then(|s| s.get("commentCount"))),
            share_count: read_i64(stats_obj.and_then(|s| s.get("shareCount"))),
        };

        let title = item
            .get("imagePost")
            .and_then(|ip| ip.get("title"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let description = item
            .get("desc")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let hashtags = item
            .get("textExtra")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter(|extra| extra.get("type").and_then(Value::as_i64) == Some(1))
                    .filter_map(|extra| extra.get("hashtagName").and_then(Value::as_str))
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let location_created = item
            .get("locationCreated")
            .and_then(Value::as_str)
            .map(str::to_string);

        let suggested_words = item
            .get("suggestedWords")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        Ok((
            post_id,
            TikTokMetadata {
                stats,
                title,
                description,
                hashtags,
                location_created,
                suggested_words,
            },
        ))
    }

    pub async fn scrape(&self, input: &str) -> Result<TikTokScrapeSuccess, TikTokScrapeError> {
        let input = input.trim();
        if !is_valid_tiktok_url(input) {
            return Err(TikTokScrapeError {
                error: "invalid.url".to_string(),
                message: Some("URL harus berupa tautan TikTok http(s) yang valid.".to_string()),
            });
        }

        self.log(&format!("Starting scrape for URL: {input}"));

        let (client, headers) =
            self.get_initial_client()
                .await
                .map_err(|msg| TikTokScrapeError {
                    error: "fetch.fail".to_string(),
                    message: Some(msg),
                })?;

        // Resolve initial redirect without following automatically so we can rewrite /photo/ -> /video/
        let no_redirect_client = Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_secs(15))
            .redirect(Policy::none())
            .build()
            .map_err(|e| TikTokScrapeError {
                error: "fetch.fail".to_string(),
                message: Some(e.to_string()),
            })?;

        let mut redirect_url = input.to_string();
        if let Ok(first) = no_redirect_client
            .get(input)
            .headers(headers.clone())
            .send()
            .await
            && first.status().is_redirection()
            && let Some(loc) = first.headers().get(LOCATION).and_then(|v| v.to_str().ok())
            && !loc.is_empty()
        {
            redirect_url = loc.to_string();
        }

        if redirect_url.contains("/photo/") {
            redirect_url = redirect_url.replace("/photo/", "/video/");
            self.log(&format!("Modified redirect URL: {redirect_url}"));
        }

        let html = client
            .get(&redirect_url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| TikTokScrapeError {
                error: "fetch.fail".to_string(),
                message: Some(format!("Gagal mengambil halaman TikTok: {e}")),
            })?
            .text()
            .await
            .map_err(|e| TikTokScrapeError {
                error: "fetch.fail".to_string(),
                message: Some(format!("Gagal membaca HTML TikTok: {e}")),
            })?;

        let (post_id, metadata) = Self::parse_rehydration_metadata(&html)?;

        let download = self
            .get_download_links(input)
            .await
            .map_err(|msg| TikTokScrapeError {
                error: "fetch.fail".to_string(),
                message: Some(msg),
            })?;

        Ok(TikTokScrapeSuccess {
            success: true,
            data: TikTokResultData { metadata, download },
            post_id,
        })
    }
}

pub fn is_valid_tiktok_url(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > 1000 {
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
    host_lower == "tiktok.com" || host_lower.ends_with(".tiktok.com")
}

fn read_i64(val: Option<&Value>) -> i64 {
    match val {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

pub async fn scrape_tiktok(url: &str) -> Result<TikTokScrapeSuccess, TikTokScrapeError> {
    let scraper = TikTokScraper::new(false);
    scraper.scrape(url).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tiktok_urls() {
        assert!(is_valid_tiktok_url(
            "https://www.tiktok.com/@nemuririi/video/7377496474835291410"
        ));
        assert!(is_valid_tiktok_url("https://vt.tiktok.com/ZSjXNEnbC/"));
        assert!(!is_valid_tiktok_url(""));
        assert!(!is_valid_tiktok_url("https://example.com/video/123"));
        assert!(!is_valid_tiktok_url("file:///etc/passwd"));
    }

    #[test]
    fn decodes_jwt_payloads_with_url_and_mp3_fields() {
        let payload_video = general_purpose::URL_SAFE_NO_PAD
            .encode(r#"{"url":"https://v16.tokcdn.com/sample.mp4","type":"video"}"#);
        let tok_video = format!("eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.{payload_video}.sig");
        let decoded_v = TikTokScraper::decode_jwt(&tok_video).expect("decode video jwt");
        assert_eq!(
            decoded_v.get("url").and_then(Value::as_str),
            Some("https://v16.tokcdn.com/sample.mp4")
        );

        let payload_mp3 = general_purpose::URL_SAFE_NO_PAD
            .encode(r#"{"mp3":"https://v16-ies-music.tiktokcdn-us.com/audio.mp3","type":"mp3"}"#);
        let tok_mp3 = format!("eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.{payload_mp3}.sig");
        let decoded_a = TikTokScraper::decode_jwt(&tok_mp3).expect("decode mp3 jwt");
        assert_eq!(
            decoded_a
                .get("url")
                .or_else(|| decoded_a.get("mp3"))
                .and_then(Value::as_str),
            Some("https://v16-ies-music.tiktokcdn-us.com/audio.mp3")
        );
    }

    #[test]
    fn parses_musicaldown_form_and_rehydration_json() {
        let form_html = r#"
            <form id="submit-form">
              <div>
                <input name="_eGE" type="text" id="link_url">
                <input name="_RZpmP" type="hidden" value="abc123def"/>
                <input name="verify" type="hidden" value="1"/>
              </div>
            </form>
        "#;
        let (u, tn, tv, v) = TikTokScraper::parse_musicaldown_form(form_html).expect("form parse");
        assert_eq!(u, "_eGE");
        assert_eq!(tn, "_RZpmP");
        assert_eq!(tv, "abc123def");
        assert_eq!(v, "1");

        let tiktok_html = r#"
            <html><body>
            <script id="__UNIVERSAL_DATA_FOR_REHYDRATION__" type="application/json">
            {
              "__DEFAULT_SCOPE__": {
                "webapp.video-detail": {
                  "statusCode": 0,
                  "statusMsg": "",
                  "itemInfo": {
                    "itemStruct": {
                      "id": "7377496474835291410",
                      "desc": "oh no desu wa #fyp",
                      "stats": { "diggCount": 66900, "playCount": 369900, "commentCount": 264, "shareCount": 2033 },
                      "textExtra": [
                        { "type": 1, "hashtagName": "fyp" },
                        { "type": 0, "hashtagName": "ignored" }
                      ],
                      "locationCreated": "ID",
                      "suggestedWords": ["salome", "nijisanji"]
                    }
                  }
                }
              }
            }
            </script>
            </body></html>
        "#;
        let (post_id, meta) =
            TikTokScraper::parse_rehydration_metadata(tiktok_html).expect("parse metadata");
        assert_eq!(post_id, "7377496474835291410");
        assert_eq!(meta.stats.like_count, 66900);
        assert_eq!(meta.stats.play_count, 369900);
        assert_eq!(meta.hashtags, vec!["fyp".to_string()]);
        assert_eq!(meta.location_created.as_deref(), Some("ID"));
    }
}

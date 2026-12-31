use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use serde_json::Value;
use std::{collections::BTreeMap, fmt};
use url::Url;

pub const DEFAULT_WORKS_BATCH_LIMIT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkId(String);

impl WorkId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl AsRef<str> for WorkId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WorkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<&str> for WorkId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for WorkId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContentQuery {
    /// Unix seconds. The default requests a full snapshot (last=0).
    pub last: Option<u64>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub cookies_json: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Authorized,
    Unauthorized,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentCount {
    pub user: u64,
    #[serde(default)]
    pub production: u64,
    #[serde(default)]
    pub page_limit: Option<usize>,
    #[serde(default)]
    pub concurrency: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purchase {
    #[serde(rename = "workno")]
    pub id: WorkId,
    #[serde(rename = "sales_date", deserialize_with = "deserialize_datetime")]
    pub purchased_at: DateTime<Utc>,
}

/// Play returns a batch of metadata, which can omit individual purchased works.
#[derive(Deserialize)]
pub struct WorksResponse {
    #[serde(deserialize_with = "deserialize_works")]
    pub works: Vec<Work>,
}

fn deserialize_works<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Work>, D::Error> {
    let rows = Vec::<PlayWork>::deserialize(deserializer)?;
    Ok(rows.into_iter().map(Work::from).collect())
}

#[derive(Deserialize)]
struct PlayWork {
    workno: WorkId,
    name: LocalizedText,
    maker: Maker,
    original_maker: Option<Maker>,
    work_type: WorkKind,
    age: AgeCategory,
    #[serde(default, deserialize_with = "deserialize_vec_or_default")]
    genre_ids: Vec<i64>,
    images: PlayImages,
    release_date: Option<DateTime<Utc>>,
    last_release_date: Option<DateTime<Utc>>,
    #[serde(default, deserialize_with = "deserialize_vec_or_default")]
    tags: Vec<PlayTag>,
    pc_file_size: Option<u64>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct PlayImages {
    #[serde(deserialize_with = "play_image_url")]
    main: Url,
    #[serde(deserialize_with = "play_image_url")]
    thumb: Url,
}

fn play_image_url<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Url, D::Error> {
    let value = String::deserialize(deserializer)?;
    // Some Play image pairs omit the scheme and inherit HTTPS from the page.
    let url = if value.starts_with("//") {
        Url::parse(&format!("https:{value}"))
    } else {
        Url::parse(&value)
    }
    .map_err(D::Error::custom)?;
    if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
        return Err(D::Error::custom("expected a web image URL"));
    }
    Ok(url)
}

#[derive(Deserialize)]
struct PlayTag {
    classification: String,
    name: String,
}

impl From<PlayWork> for Work {
    fn from(mut row: PlayWork) -> Self {
        // Never let extra wire fields shadow serialized cache keys. In particular,
        // purchases come from content/sales, not the nullable batch sales_date.
        for key in [
            "age_category",
            "work_files",
            "regist_date",
            "sales_date",
            "upgrade_date",
            "content_size",
        ] {
            row.extra.remove(key);
        }
        Self {
            id: row.workno,
            name: row.name,
            maker: row.original_maker.unwrap_or(row.maker),
            work_kind: row.work_type,
            age_category: row.age,
            genre_ids: row.genre_ids,
            thumbnail: WorkThumbnail {
                full: row.images.main,
                small_square: row.images.thumb,
            },
            registered_at: row.release_date,
            published_at: row.release_date,
            updated_at: row.last_release_date,
            tags: row
                .tags
                .into_iter()
                .map(|tag| WorkTag {
                    key: tag.classification,
                    value: tag.name,
                })
                .collect(),
            content_size: row.pc_file_size,
            extra: row.extra,
        }
    }
}

/// Normalized library record. Its serialized keys are consumed by SQLite queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    #[serde(rename = "workno")]
    pub id: WorkId,
    pub name: LocalizedText,
    pub maker: Maker,
    #[serde(rename = "work_type")]
    pub work_kind: WorkKind,
    #[serde(rename = "age_category")]
    pub age_category: AgeCategory,
    #[serde(
        rename = "genre_ids",
        default,
        deserialize_with = "deserialize_vec_or_default"
    )]
    pub genre_ids: Vec<i64>,
    #[serde(rename = "work_files")]
    pub thumbnail: WorkThumbnail,
    #[serde(
        rename = "regist_date",
        default,
        deserialize_with = "deserialize_optional_datetime"
    )]
    pub registered_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "sales_date",
        default,
        deserialize_with = "deserialize_optional_datetime"
    )]
    pub published_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "upgrade_date",
        default,
        deserialize_with = "deserialize_optional_datetime"
    )]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default, deserialize_with = "deserialize_vec_or_default")]
    pub tags: Vec<WorkTag>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_size: Option<u64>,
    #[serde(flatten, default)]
    pub extra: BTreeMap<String, Value>,
}

pub type LocalizedText = BTreeMap<Language, String>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    English,
    Japanese,
    Korean,
    Taiwanese,
    Chinese,
    Unknown(String),
}

impl Language {
    pub fn code(&self) -> &str {
        match self {
            Self::English => "en_US",
            Self::Japanese => "ja_JP",
            Self::Korean => "ko_KR",
            Self::Taiwanese => "zh_TW",
            Self::Chinese => "zh_CN",
            Self::Unknown(code) => code,
        }
    }
}

impl Serialize for Language {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "en_US" => Self::English,
            "ja_JP" => Self::Japanese,
            "ko_KR" => Self::Korean,
            "zh_TW" => Self::Taiwanese,
            "zh_CN" => Self::Chinese,
            _ => Self::Unknown(value),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Maker {
    pub id: String,
    pub name: LocalizedText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkKind {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgeCategory {
    All,
    R15,
    R18,
    Unknown(String),
}

impl Serialize for AgeCategory {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = match self {
            Self::All => "all",
            Self::R15 => "r15",
            Self::R18 => "r18",
            Self::Unknown(value) => value,
        };
        serializer.serialize_str(value)
    }
}

impl<'de> Deserialize<'de> for AgeCategory {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "all" => Self::All,
            "r15" => Self::R15,
            "r18" => Self::R18,
            _ => Self::Unknown(value),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkThumbnail {
    #[serde(rename = "main")]
    pub full: Url,
    #[serde(rename = "sam")]
    pub small_square: Url,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkTag {
    #[serde(rename = "class")]
    pub key: String,
    #[serde(rename = "name")]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicWork {
    #[serde(rename = "workno")]
    pub id: WorkId,
    #[serde(rename = "work_name", default)]
    pub name: Option<String>,
    #[serde(default)]
    pub maker_id: Option<String>,
    #[serde(default)]
    pub maker_name: Option<String>,
    #[serde(rename = "work_type", default)]
    pub work_kind: Option<String>,
    #[serde(rename = "work_type_string", default)]
    pub work_kind_label: Option<String>,
    #[serde(default)]
    pub age_category: Option<Value>,
    #[serde(rename = "age_category_string", default)]
    pub age_category_label: Option<String>,
    #[serde(default)]
    pub image_main: Option<PublicWorkImage>,
    #[serde(default)]
    pub image_thumb: Option<String>,
    #[serde(rename = "regist_date", default)]
    pub registered_at: Option<String>,
    #[serde(rename = "sales_date", default)]
    pub published_at: Option<String>,
    #[serde(rename = "update_date", default)]
    pub updated_at: Option<String>,
    #[serde(rename = "contents_file_size", default)]
    pub content_size: Option<Value>,
    #[serde(flatten, default)]
    pub extra: BTreeMap<String, Value>,
}

impl PublicWork {
    pub fn image_main_url(&self) -> Option<&str> {
        self.image_main.as_ref().and_then(PublicWorkImage::url)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PublicWorkImage {
    Url(String),
    Object(PublicWorkImageObject),
}

impl PublicWorkImage {
    pub fn url(&self) -> Option<&str> {
        match self {
            Self::Url(value) => Some(value),
            Self::Object(image) => image.url.as_deref().or(image.relative_url.as_deref()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicWorkImageObject {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub relative_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadResolution {
    Direct {
        stream_request: DownloadStreamRequest,
    },
    Split {
        location: Url,
    },
    SerialRequired {
        location: Url,
    },
    UnknownRedirect {
        location: Url,
    },
    Unavailable {
        reason: DownloadUnavailableReason,
    },
}

impl DownloadResolution {
    pub fn from_redirect_location(location: Url) -> Self {
        let host = location.host_str().unwrap_or_default();
        let path = location.path();

        if host == "www.dlsite.com"
            && (path.starts_with("/home/download/split") || path.starts_with("/home/split"))
        {
            return Self::Split { location };
        }

        if host == "www.dlsite.com"
            && (path.starts_with("/home/download/serial") || path.starts_with("/home/serial"))
        {
            return Self::SerialRequired { location };
        }

        if host == "www.dlsite.com" && path.starts_with("/home/download") {
            return Self::Direct {
                stream_request: DownloadStreamRequest { url: location },
            };
        }

        Self::UnknownRedirect { location }
    }

    pub fn location(&self) -> Option<&Url> {
        match self {
            Self::Direct { stream_request } => Some(&stream_request.url),
            Self::Split { location }
            | Self::SerialRequired { location }
            | Self::UnknownRedirect { location } => Some(location),
            Self::Unavailable { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadStreamRequest {
    pub url: Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadPlan {
    pub work_id: WorkId,
    pub files: Vec<DownloadFile>,
    pub serial_numbers: Vec<SerialNumber>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadFile {
    pub kind: DownloadFileKind,
    pub stream_request: DownloadStreamRequest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadFileKind {
    Direct,
    SplitPart { number: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDownloadPage {
    pub page_url: Url,
    pub parts: Vec<SplitDownloadPart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDownloadPart {
    pub number: u32,
    pub stream_request: DownloadStreamRequest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialDownloadPage {
    pub page_url: Url,
    pub serial_numbers: Vec<SerialNumber>,
    pub stream_request: DownloadStreamRequest,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SerialNumber {
    pub label: String,
    pub value: String,
}

impl fmt::Debug for SerialNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SerialNumber")
            .field("label", &self.label)
            .field("value", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadUnavailableReason {
    NotAuthorized,
    NotFound,
    UnexpectedStatus {
        status: u16,
        body_snippet: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadByteRange {
    start: u64,
    end_inclusive: Option<u64>,
}

impl DownloadByteRange {
    pub const fn from_start(start: u64) -> Self {
        Self {
            start,
            end_inclusive: None,
        }
    }

    pub const fn first_byte() -> Self {
        Self {
            start: 0,
            end_inclusive: Some(0),
        }
    }

    pub fn inclusive(start: u64, end_inclusive: u64) -> Option<Self> {
        if end_inclusive < start {
            return None;
        }

        Some(Self {
            start,
            end_inclusive: Some(end_inclusive),
        })
    }

    pub fn header_value(&self) -> String {
        match self.end_inclusive {
            Some(end) => format!("bytes={}-{}", self.start, end),
            None => format!("bytes={}-", self.start),
        }
    }
}

pub(crate) fn deserialize_datetime<'de, D>(
    deserializer: D,
) -> std::result::Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    parse_dlsite_datetime(&value).map_err(D::Error::custom)
}

pub(crate) fn deserialize_optional_datetime<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    value
        .as_deref()
        .map(parse_dlsite_datetime)
        .transpose()
        .map_err(D::Error::custom)
}

pub(crate) fn deserialize_vec_or_default<'de, D, T>(
    deserializer: D,
) -> std::result::Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

fn parse_dlsite_datetime(value: &str) -> std::result::Result<DateTime<Utc>, String> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(value) {
        return Ok(parsed.with_timezone(&Utc));
    }

    if let Ok(parsed) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        return Ok(DateTime::from_naive_utc_and_offset(parsed, Utc));
    }

    if let Ok(parsed) = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S") {
        return Ok(DateTime::from_naive_utc_and_offset(parsed, Utc));
    }

    if let Ok(parsed) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        let datetime = parsed
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| format!("invalid date value: {value}"))?;
        return Ok(DateTime::from_naive_utc_and_offset(datetime, Utc));
    }

    Err(format!("unsupported DLsite datetime value: {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_download_redirects() {
        let direct =
            Url::parse("https://www.dlsite.com/home/download/=/product_id/RJ123456.html").unwrap();
        assert!(matches!(
            DownloadResolution::from_redirect_location(direct),
            DownloadResolution::Direct { .. }
        ));

        let split =
            Url::parse("https://www.dlsite.com/home/split/=/product_id/RJ123456.html").unwrap();
        assert!(matches!(
            DownloadResolution::from_redirect_location(split),
            DownloadResolution::Split { .. }
        ));

        let split_download =
            Url::parse("https://www.dlsite.com/home/download/split/=/product_id/RJ123456.html")
                .unwrap();
        assert!(matches!(
            DownloadResolution::from_redirect_location(split_download),
            DownloadResolution::Split { .. }
        ));

        let serial =
            Url::parse("https://www.dlsite.com/home/serial/=/product_id/RJ123456.html").unwrap();
        assert!(matches!(
            DownloadResolution::from_redirect_location(serial),
            DownloadResolution::SerialRequired { .. }
        ));

        let serial_download =
            Url::parse("https://www.dlsite.com/home/download/serial/=/product_id/RJ123456.html")
                .unwrap();
        assert!(matches!(
            DownloadResolution::from_redirect_location(serial_download),
            DownloadResolution::SerialRequired { .. }
        ));
    }

    #[test]
    fn decodes_content_count_limits() {
        let count: ContentCount = serde_json::from_str(
            r#"{"user":1223,"production":0,"page_limit":1000,"concurrency":6}"#,
        )
        .unwrap();

        assert_eq!(count.user, 1223);
        assert_eq!(count.production, 0);
        assert_eq!(count.page_limit, Some(1000));
        assert_eq!(count.concurrency, Some(6));
    }

    #[test]
    fn formats_download_byte_ranges() {
        assert_eq!(DownloadByteRange::first_byte().header_value(), "bytes=0-0");
        assert_eq!(
            DownloadByteRange::from_start(1024).header_value(),
            "bytes=1024-"
        );
        assert_eq!(
            DownloadByteRange::inclusive(10, 20).unwrap().header_value(),
            "bytes=10-20"
        );
        assert!(DownloadByteRange::inclusive(20, 10).is_none());
    }

    #[test]
    fn decodes_v4_batch_as_stable_library_records() {
        let response: WorksResponse =
            serde_json::from_str(include_str!("../tests/fixtures/works-v4.json")).unwrap();
        let [translated, original] = response.works.as_slice() else {
            panic!("expected two works")
        };
        assert_eq!(translated.id.as_ref(), "RJ000001");
        assert_eq!(translated.name.get(&Language::English).unwrap(), "Work");
        assert_eq!(translated.maker.id, "RG00001");
        assert_eq!(translated.work_kind.code, "SOU");
        assert_eq!(translated.age_category, AgeCategory::R18);
        assert_eq!(translated.tags[0].key, "genre");
        assert_eq!(translated.tags[0].value, "tag");
        assert_eq!(translated.published_at, translated.registered_at);
        assert!(translated.updated_at > translated.published_at);
        assert!(!translated.extra.contains_key("sales_date"));
        assert_eq!(translated.extra["downloadable"], true);
        let cached = serde_json::to_value(translated).unwrap();
        assert_eq!(cached["sales_date"], "2024-01-02T03:04:05Z");
        assert_eq!(cached["work_files"]["sam"], "https://example.org/thumb.jpg");
        assert_eq!(cached["tags"][0]["class"], "genre");
        assert_eq!(cached["content_size"], 12345);
        assert_eq!(original.maker.id, "RG00002");
        assert_eq!(
            original.thumbnail.full.as_str(),
            "https://example.org/2.jpg"
        );
        assert_eq!(
            original.thumbnail.small_square.as_str(),
            "https://example.org/2_thumb.jpg"
        );
        assert_eq!(original.registered_at, None);
        assert_eq!(original.published_at, None);
        assert_eq!(original.updated_at, None);
        assert!(original.tags.is_empty());
    }

    #[test]
    fn empty_batch_is_valid_but_incomplete_metadata_is_an_error() {
        assert!(
            serde_json::from_str::<WorksResponse>(r#"{"works":[]}"#)
                .unwrap()
                .works
                .is_empty()
        );
        assert!(
            serde_json::from_str::<WorksResponse>(r#"{"works":[{"workno":"RJ000001"}]}"#).is_err()
        );
    }
}

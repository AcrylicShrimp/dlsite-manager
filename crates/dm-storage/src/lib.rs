use serde::Deserialize;
mod names;
use names::{preferred_name, product_query, push_valid_name_map};
pub use names::{LanguagePriority, DEFAULT_LANGUAGE_PRIORITY};
mod finalization;
pub use finalization::DownloadFinalization;
use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteQueryResult},
    QueryBuilder, Row, Sqlite, SqlitePool, Transaction,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
const LIBRARY_ROOT_KEY: &str = "library_root";
const DOWNLOAD_ROOT_KEY: &str = "download_root";
const LANGUAGE_PRIORITY_KEY: &str = "language_priority";
const MISSING_WORK_DETAIL_STATUS: &str = "missing_from_content_works";
const CUSTOM_TAG_MAX_CHARS: usize = 64;
pub const LOCAL_PRODUCT_OWNER_ID: &str = "__local__";
pub const LOCAL_PRODUCT_OWNER_LABEL: &str = "Local";

pub type Result<T> = std::result::Result<T, StorageError>;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("database migration error")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("write transaction is already finished")]
    TransactionFinished,
    #[error("{entity} not found: {id}")]
    NotFound { entity: &'static str, id: String },
    #[error("invalid stored value for {field}: {value}")]
    InvalidStoredValue { field: &'static str, value: String },
    #[error("invalid custom tag {tag:?}: {reason}")]
    InvalidCustomTag { tag: String, reason: &'static str },
    #[error("invalid language priority: {0}")]
    InvalidLanguagePriority(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkDownloadStatus {
    NotDownloaded,
    Downloading,
    Downloaded,
    Failed,
    Cancelled,
}

impl WorkDownloadStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotDownloaded => "not_downloaded",
            Self::Downloading => "downloading",
            Self::Downloaded => "downloaded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    fn from_storage_value(value: &str) -> Result<Self> {
        match value {
            "downloading" => Ok(Self::Downloading),
            "downloaded" => Ok(Self::Downloaded),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err(StorageError::InvalidStoredValue {
                field: "work_downloads.status",
                value: value.to_owned(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkDownloadState {
    pub status: WorkDownloadStatus,
    pub local_path: Option<String>,
    pub staging_path: Option<String>,
    pub unpack_policy: Option<String>,
    pub bytes_received: u64,
    pub bytes_total: Option<u64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub updated_at: Option<String>,
}

impl Default for WorkDownloadState {
    fn default() -> Self {
        Self {
            status: WorkDownloadStatus::NotDownloaded,
            local_path: None,
            staging_path: None,
            unpack_policy: None,
            bytes_received: 0,
            bytes_total: None,
            error_code: None,
            error_message: None,
            started_at: None,
            completed_at: None,
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkDownloadUpdate {
    pub work_id: String,
    pub status: WorkDownloadStatus,
    pub local_path: Option<String>,
    pub staging_path: Option<String>,
    pub unpack_policy: String,
    pub bytes_received: u64,
    pub bytes_total: Option<u64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub updated_at: String,
}

impl From<WorkDownloadUpdate> for WorkDownloadState {
    fn from(update: WorkDownloadUpdate) -> Self {
        Self {
            status: update.status,
            local_path: update.local_path,
            staging_path: update.staging_path,
            unpack_policy: Some(update.unpack_policy),
            bytes_received: update.bytes_received,
            bytes_total: update.bytes_total,
            error_code: update.error_code,
            error_message: update.error_message,
            started_at: update.started_at,
            completed_at: update.completed_at,
            updated_at: Some(update.updated_at),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalWorkDownloadImport {
    pub work: CachedWork,
    pub download: WorkDownloadUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppSettings {
    pub library_root: Option<String>,
    pub download_root: Option<String>,
    pub language_priority: LanguagePriority,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppSettingsPatch {
    pub library_root: Option<String>,
    pub download_root: Option<String>,
    pub language_priority: Option<LanguagePriority>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub label: String,
    pub customer_id: String,
    pub enabled: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_login_at: Option<String>,
    pub last_sync_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpsert {
    pub id: String,
    pub label: String,
    pub customer_id: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedWork {
    pub work_id: String,
    pub title_json: String,
    pub maker_id: Option<String>,
    pub maker_json: Option<String>,
    pub work_type: Option<String>,
    pub age_category: Option<String>,
    pub thumbnail_url: Option<String>,
    pub registered_at: Option<String>,
    pub published_at: Option<String>,
    pub updated_at: Option<String>,
    pub raw_json: String,
    pub last_detail_sync_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountWork {
    pub work_id: String,
    pub purchased_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSyncCommit {
    pub sync_run_id: String,
    pub account_id: String,
    pub started_at: String,
    pub completed_at: String,
    pub works: Vec<CachedWork>,
    pub account_works: Vec<AccountWork>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncFailure {
    pub sync_run_id: String,
    pub account_id: String,
    pub started_at: String,
    pub completed_at: String,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncCancellation {
    pub sync_run_id: String,
    pub account_id: String,
    pub started_at: String,
    pub completed_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncRunStatus {
    Started,
    Completed,
    Failed,
    Cancelled,
}

impl SyncRunStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "started" => Ok(Self::Started),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err(StorageError::InvalidStoredValue {
                field: "sync_runs.status",
                value: value.to_owned(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncRun {
    pub id: String,
    pub account_id: String,
    pub status: SyncRunStatus,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductSort {
    TitleAsc,
    LatestPurchaseDesc,
    PublishedAtDesc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductAgeCategory {
    All,
    R15,
    R18,
}

impl ProductAgeCategory {
    fn as_storage_value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::R15 => "r15",
            Self::R18 => "r18",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductTypeGroup {
    Audio,
    Video,
    Game,
    Image,
    Other,
}

impl ProductTypeGroup {
    fn as_storage_value(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Game => "game",
            Self::Image => "image",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductSourceGroup {
    Owned,
    LocalOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductListQuery {
    pub hidden_only: bool,
    pub search: Option<String>,
    pub account_id: Option<String>,
    pub account_ids: Vec<String>,
    pub type_group: Option<ProductTypeGroup>,
    pub type_groups: Vec<ProductTypeGroup>,
    pub age_category: Option<ProductAgeCategory>,
    pub age_categories: Vec<ProductAgeCategory>,
    pub source_groups: Vec<ProductSourceGroup>,
    pub maker_keys: Vec<String>,
    pub language_priority: LanguagePriority,
    pub custom_tag_names: Vec<String>,
    pub excluded_custom_tag_names: Vec<String>,
    pub sort: ProductSort,
    pub limit: u32,
    pub offset: u32,
}

impl Default for ProductListQuery {
    fn default() -> Self {
        Self {
            hidden_only: false,
            search: None,
            account_id: None,
            account_ids: Vec::new(),
            type_group: None,
            type_groups: Vec::new(),
            age_category: None,
            age_categories: Vec::new(),
            source_groups: Vec::new(),
            maker_keys: Vec::new(),
            language_priority: LanguagePriority::default(),
            custom_tag_names: Vec::new(),
            excluded_custom_tag_names: Vec::new(),
            sort: ProductSort::LatestPurchaseDesc,
            limit: 100,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductListPage {
    pub total_count: u64,
    pub products: Vec<ProductListItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductFilterFacets {
    pub makers: Vec<ProductMakerFacet>,
    pub custom_tags: Vec<ProductCustomTagFacet>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductMakerFacet {
    pub key: String,
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductCustomTagFacet {
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductListItem {
    pub work_id: String,
    pub title: String,
    pub maker_name: Option<String>,
    pub work_type: Option<String>,
    pub age_category: Option<String>,
    pub thumbnail_url: Option<String>,
    pub content_size_bytes: Option<u64>,
    pub published_at: Option<String>,
    pub updated_at: Option<String>,
    pub earliest_purchased_at: Option<String>,
    pub latest_purchased_at: Option<String>,
    pub credit_groups: Vec<ProductCreditGroup>,
    pub custom_tags: Vec<ProductCustomTag>,
    pub download: WorkDownloadState,
    pub owners: Vec<ProductOwner>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductDetail {
    pub work_id: String,
    pub title: String,
    pub title_variants: Vec<ProductTextValue>,
    pub maker_id: Option<String>,
    pub maker_name: Option<String>,
    pub maker_names: Vec<ProductTextValue>,
    pub work_type: Option<String>,
    pub age_category: Option<String>,
    pub thumbnail_url: Option<String>,
    pub content_size_bytes: Option<u64>,
    pub registered_at: Option<String>,
    pub published_at: Option<String>,
    pub updated_at: Option<String>,
    pub last_detail_sync_at: String,
    pub earliest_purchased_at: Option<String>,
    pub latest_purchased_at: Option<String>,
    pub credit_groups: Vec<ProductCreditGroup>,
    pub tags: Vec<ProductTag>,
    pub custom_tags: Vec<ProductCustomTag>,
    pub download: WorkDownloadState,
    pub owners: Vec<ProductOwner>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductTextValue {
    pub language: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductCreditGroup {
    pub kind: String,
    pub label: String,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductTag {
    pub class: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductCustomTag {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductOwner {
    pub account_id: String,
    pub label: String,
    pub purchased_at: Option<String>,
}

#[derive(Clone)]
pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);

        Self::connect_with(options).await
    }

    pub async fn open_in_memory() -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(":memory:")
            .foreign_keys(true);

        Self::connect_with(options).await
    }

    pub async fn connect_with(options: SqliteConnectOptions) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;

        Ok(Self { pool })
    }

    pub async fn run_migrations(&self) -> Result<()> {
        MIGRATOR.run(&self.pool).await?;
        Ok(())
    }

    pub async fn begin_write(&self) -> Result<WriteTransaction<'_>> {
        let transaction = self.pool.begin().await?;
        Ok(WriteTransaction {
            transaction: Some(transaction),
        })
    }

    pub async fn app_settings(&self) -> Result<AppSettings> {
        let rows = sqlx::query("SELECT key, value FROM app_settings")
            .fetch_all(&self.pool)
            .await?;
        let mut settings = AppSettings::default();

        for row in rows {
            let key: String = row.try_get("key")?;
            let value: String = row.try_get("value")?;

            match key.as_str() {
                LIBRARY_ROOT_KEY => settings.library_root = Some(value),
                DOWNLOAD_ROOT_KEY => settings.download_root = Some(value),
                LANGUAGE_PRIORITY_KEY => {
                    settings.language_priority = LanguagePriority::from_stored(&value)?
                }
                _ => {}
            }
        }

        Ok(settings)
    }

    pub async fn save_app_settings_patch(&self, patch: &AppSettingsPatch) -> Result<AppSettings> {
        let mut transaction = self.begin_write().await?;
        let priority = if let Some(priority) = &patch.language_priority {
            priority.clone()
        } else {
            let connection = transaction
                .transaction
                .as_mut()
                .ok_or(StorageError::TransactionFinished)?;
            let stored: Option<String> =
                sqlx::query_scalar("SELECT value FROM app_settings WHERE key = ?")
                    .bind(LANGUAGE_PRIORITY_KEY)
                    .fetch_optional(&mut **connection)
                    .await?;
            stored
                .as_deref()
                .map(LanguagePriority::from_stored)
                .transpose()?
                .unwrap_or_default()
        };
        transaction
            .set_setting(LIBRARY_ROOT_KEY, patch.library_root.as_deref())
            .await?;
        transaction
            .set_setting(DOWNLOAD_ROOT_KEY, patch.download_root.as_deref())
            .await?;
        if patch.language_priority.is_some() {
            transaction
                .set_setting(LANGUAGE_PRIORITY_KEY, Some(&priority.to_json()))
                .await?;
        }
        transaction.commit().await?;
        Ok(AppSettings {
            library_root: patch.library_root.clone(),
            download_root: patch.download_root.clone(),
            language_priority: priority,
        })
    }

    pub async fn accounts(&self) -> Result<Vec<Account>> {
        let rows = sqlx::query(
            "SELECT id, label, customer_id, enabled, created_at,
                    updated_at, last_login_at, last_sync_at
             FROM accounts
             ORDER BY label COLLATE NOCASE ASC, id ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(account_from_row).collect()
    }

    pub async fn save_account(&self, account: &AccountUpsert) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.upsert_account(account).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn set_account_enabled(&self, account_id: &str, enabled: bool) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.set_account_enabled(account_id, enabled).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn delete_account(&self, account_id: &str) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.delete_account(account_id).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn record_account_login(&self, account_id: &str, logged_in_at: &str) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction
            .record_account_login(account_id, logged_in_at)
            .await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn commit_account_sync(&self, sync: &AccountSyncCommit) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.commit_account_sync(sync).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn record_sync_failure(&self, failure: &SyncFailure) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.record_sync_failure(failure).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn record_sync_cancellation(&self, cancellation: &SyncCancellation) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.record_sync_cancellation(cancellation).await?;
        transaction.commit().await?;

        Ok(())
    }

    pub async fn sync_runs_for_account(&self, account_id: &str) -> Result<Vec<SyncRun>> {
        let rows = sqlx::query(
            "SELECT id, account_id, status, started_at, completed_at, error_code,
                    error_message
             FROM sync_runs
             WHERE account_id = ?1
             ORDER BY started_at DESC, id DESC",
        )
        .bind(account_id)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(sync_run_from_row).collect()
    }

    pub async fn download_account_for_work(
        &self,
        work_id: &str,
        account_id: Option<&str>,
    ) -> Result<Account> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT a.id, a.label, a.customer_id, a.enabled,
                    a.created_at, a.updated_at, a.last_login_at, a.last_sync_at
             FROM account_works aw
             JOIN accounts a ON a.id = aw.account_id
             WHERE aw.work_id = ",
        );

        builder.push_bind(work_id.to_owned());
        builder.push(" AND aw.is_current = 1 AND a.enabled = 1");

        if let Some(account_id) = account_id {
            builder.push(" AND aw.account_id = ");
            builder.push_bind(account_id.to_owned());
        }

        builder.push(" ORDER BY lower(a.label) ASC, a.id ASC LIMIT 1");

        builder
            .build()
            .fetch_optional(&self.pool)
            .await?
            .map(account_from_row)
            .transpose()?
            .ok_or_else(|| StorageError::NotFound {
                entity: "download account for work",
                id: match account_id {
                    Some(account_id) => format!("{work_id}/{account_id}"),
                    None => work_id.to_owned(),
                },
            })
    }

    pub async fn work_download_state(&self, work_id: &str) -> Result<WorkDownloadState> {
        let row = sqlx::query(
            "SELECT status, local_path, staging_path, unpack_policy, bytes_received,
                    bytes_total, error_code, error_message, started_at, completed_at,
                    updated_at
             FROM work_downloads
             WHERE work_id = ?1",
        )
        .bind(work_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(work_download_state_from_row)
            .transpose()
            .map(|state| state.unwrap_or_default())
    }

    pub async fn save_work_download(&self, download: &WorkDownloadUpdate) -> Result<()> {
        let mut transaction = self.begin_write().await?;

        transaction.save_work_download(download).await?;
        transaction.commit().await
    }

    pub async fn delete_work_download(&self, work_id: &str) -> Result<()> {
        let mut transaction = self.begin_write().await?;

        transaction.delete_work_download(work_id).await?;
        transaction.commit().await
    }

    pub async fn import_local_work_downloads(
        &self,
        imports: &[LocalWorkDownloadImport],
    ) -> Result<()> {
        self.import_local_work_downloads_with_metadata(imports, &[])
            .await
    }

    pub async fn import_local_work_downloads_with_metadata(
        &self,
        imports: &[LocalWorkDownloadImport],
        metadata_works: &[CachedWork],
    ) -> Result<()> {
        let mut transaction = self.begin_write().await?;

        for import in imports {
            transaction.insert_work_if_missing(&import.work).await?;
            transaction
                .insert_work_download_if_missing(&import.download)
                .await?;
        }

        for work in metadata_works {
            transaction.upsert_work(work).await?;
        }

        transaction.commit().await
    }

    pub async fn work_needs_local_metadata_hydration(&self, work_id: &str) -> Result<bool> {
        let row = sqlx::query(
            "SELECT title_json, maker_json, raw_json
             FROM works
             WHERE work_id = ?1",
        )
        .bind(work_id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(true);
        };

        let title_json: String = row.try_get("title_json")?;
        let maker_json: Option<String> = row.try_get("maker_json")?;
        let title = preferred_name(Some(&title_json)).unwrap_or_else(|| work_id.to_owned());
        let maker_name = preferred_name(maker_json.as_deref());
        let raw_json: String = row.try_get("raw_json")?;

        Ok(cached_work_needs_local_metadata_hydration(
            work_id,
            &title,
            maker_name.as_deref(),
            &raw_json,
        ))
    }

    pub async fn set_work_hidden(&self, work_id: &str, hidden: bool) -> Result<()> {
        let mut transaction = self.begin_write().await?;
        transaction.set_work_hidden(work_id, hidden).await?;
        transaction.commit().await
    }

    pub async fn set_work_custom_tags(
        &self,
        work_id: &str,
        tags: &[String],
    ) -> Result<Vec<ProductCustomTag>> {
        let tags = normalize_custom_tags(tags)?;
        let mut transaction = self.begin_write().await?;

        transaction.set_work_custom_tags(work_id, &tags).await?;
        transaction.commit().await?;

        Ok(tags
            .into_iter()
            .map(|name| ProductCustomTag { name })
            .collect())
    }

    pub async fn work_custom_tags(&self, work_id: &str) -> Result<Vec<ProductCustomTag>> {
        let mut tags_by_work_id = self
            .work_custom_tags_for_work_ids(&[work_id.to_owned()])
            .await?;

        Ok(tags_by_work_id.remove(work_id).unwrap_or_default())
    }

    pub async fn list_products(&self, query: &ProductListQuery) -> Result<ProductListPage> {
        let total_count = self.count_products(query).await?;
        let products = self.fetch_product_page(query).await?;

        Ok(ProductListPage {
            total_count,
            products,
        })
    }

    pub async fn available_name_languages(&self) -> Result<Vec<String>> {
        let mut builder = QueryBuilder::<Sqlite>::new("");
        for (index, column) in ["w.title_json", "w.maker_json"].iter().enumerate() {
            if index > 0 {
                builder.push(" UNION ");
            }
            builder.push("SELECT name.key AS code FROM works w, json_each(");
            push_valid_name_map(&mut builder, column);
            builder.push(") AS name WHERE name.type = 'text' AND trim(name.value) <> '' AND trim(name.key) <> ''");
        }
        builder.push(" ORDER BY code COLLATE BINARY");
        Ok(builder.build_query_scalar().fetch_all(&self.pool).await?)
    }

    pub async fn product_filter_facets(
        &self,
        query: &ProductListQuery,
    ) -> Result<ProductFilterFacets> {
        let mut builder = product_query(&query.language_priority);
        builder.push(
            ", matching_makers AS (
                SELECT w.work_id, w.maker_key, w.maker_json
                FROM named_works w WHERE w.maker_key IS NOT NULL",
        );
        push_product_visibility_filter(&mut builder, query);
        push_product_filters_internal(&mut builder, query, false, true);
        builder.push(
            "), maker_counts AS (
                SELECT maker_key, COUNT(DISTINCT work_id) AS work_count
                FROM matching_makers GROUP BY maker_key
            ), maker_labels AS (
                SELECT w.maker_key, trim(name.value) AS maker_label,
                    ROW_NUMBER() OVER (
                        PARTITION BY w.maker_key
                        ORDER BY priority.rank IS NULL, priority.rank,
                            name.key COLLATE BINARY, trim(name.value) COLLATE BINARY
                    ) AS label_rank
                FROM matching_makers w JOIN json_each(",
        );
        push_valid_name_map(&mut builder, "w.maker_json");
        builder.push(
            ") AS name LEFT JOIN name_priority priority ON priority.code = name.key
                WHERE name.type = 'text' AND trim(name.value) <> ''
            )
            SELECT counts.maker_key, labels.maker_label, counts.work_count
            FROM maker_counts counts
            JOIN maker_labels labels ON labels.maker_key = counts.maker_key AND labels.label_rank = 1
            ORDER BY counts.work_count DESC, lower(labels.maker_label) ASC,
                labels.maker_label COLLATE BINARY, counts.maker_key COLLATE BINARY",
        );

        let rows = builder.build().fetch_all(&self.pool).await?;
        let makers = rows
            .into_iter()
            .map(|row| {
                let count: i64 = row.try_get("work_count")?;
                Ok(ProductMakerFacet {
                    key: row.try_get("maker_key")?,
                    name: row.try_get("maker_label")?,
                    count: count.max(0) as u64,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let mut builder = product_query(&query.language_priority);
        builder.push(
            "SELECT
                MIN(wct.name) AS tag_name,
                COUNT(DISTINCT w.work_id) AS work_count
             FROM named_works w
             JOIN work_custom_tags wct ON wct.work_id = w.work_id
             WHERE 1 = 1",
        );

        push_product_visibility_filter(&mut builder, query);
        push_product_filters_internal(&mut builder, query, true, false);
        builder.push(
            " GROUP BY wct.normalized_name
             ORDER BY work_count DESC, lower(tag_name) ASC, tag_name ASC",
        );

        let rows = builder.build().fetch_all(&self.pool).await?;
        let custom_tags = rows
            .into_iter()
            .map(|row| {
                let count: i64 = row.try_get("work_count")?;
                Ok(ProductCustomTagFacet {
                    name: row.try_get("tag_name")?,
                    count: count.max(0) as u64,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(ProductFilterFacets {
            makers,
            custom_tags,
        })
    }

    pub async fn product_detail(
        &self,
        work_id: &str,
        priority: &LanguagePriority,
    ) -> Result<ProductDetail> {
        let mut builder = product_query(priority);
        builder.push(
            "SELECT
                w.work_id,
                w.title,
                w.title_json,
                w.maker_id,
                w.maker_name,
                w.maker_json,
                w.work_type,
                w.age_category,
                w.thumbnail_url,
                w.registered_at,
                w.published_at,
                w.updated_at,
                w.raw_json,
                w.last_detail_sync_at,
                (
                    SELECT MIN(owned_aw.purchased_at)
                    FROM account_works owned_aw
                    JOIN accounts owned_a ON owned_a.id = owned_aw.account_id
                    WHERE owned_aw.work_id = w.work_id
                        AND owned_aw.is_current = 1
                        AND owned_a.enabled = 1
                ) AS earliest_purchased_at,
                (
                    SELECT MAX(owned_aw.purchased_at)
                    FROM account_works owned_aw
                    JOIN accounts owned_a ON owned_a.id = owned_aw.account_id
                    WHERE owned_aw.work_id = w.work_id
                        AND owned_aw.is_current = 1
                        AND owned_a.enabled = 1
                ) AS latest_purchased_at,
                wd.status AS download_status,
                wd.local_path AS download_local_path,
                wd.staging_path AS download_staging_path,
                wd.unpack_policy AS download_unpack_policy,
                wd.bytes_received AS download_bytes_received,
                wd.bytes_total AS download_bytes_total,
                wd.error_code AS download_error_code,
                wd.error_message AS download_error_message,
                wd.started_at AS download_started_at,
                wd.completed_at AS download_completed_at,
                wd.updated_at AS download_updated_at
             FROM named_works w
             LEFT JOIN work_downloads wd ON wd.work_id = w.work_id
             WHERE w.work_id = ",
        );
        builder.push_bind(work_id.to_owned());
        builder.push(
            "
                AND COALESCE(
                    CASE
                        WHEN json_valid(w.raw_json) THEN json_extract(w.raw_json, '$.detail_status')
                    END,
                    ''
                ) <> ",
        );
        builder.push_bind(MISSING_WORK_DETAIL_STATUS);
        let row = builder
            .build()
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| StorageError::NotFound {
                entity: "product detail",
                id: work_id.to_owned(),
            })?;

        let raw_json: String = row.try_get("raw_json")?;
        let download = work_download_state_from_product_row(&row)?;
        let mut owners = self.product_owners(work_id).await?;
        let custom_tags = self.work_custom_tags(work_id).await?;

        if owners.is_empty() {
            owners.push(local_product_owner());
        }

        Ok(ProductDetail {
            work_id: row.try_get("work_id")?,
            title: row.try_get("title")?,
            title_variants: product_text_values_from_json(&row.try_get::<String, _>("title_json")?),
            maker_id: row.try_get("maker_id")?,
            maker_name: row.try_get("maker_name")?,
            maker_names: row
                .try_get::<Option<String>, _>("maker_json")?
                .as_deref()
                .map(product_text_values_from_json)
                .unwrap_or_default(),
            work_type: row.try_get("work_type")?,
            age_category: row.try_get("age_category")?,
            thumbnail_url: row.try_get("thumbnail_url")?,
            content_size_bytes: product_content_size_from_raw_json(&raw_json),
            registered_at: row.try_get("registered_at")?,
            published_at: row.try_get("published_at")?,
            updated_at: row.try_get("updated_at")?,
            last_detail_sync_at: row.try_get("last_detail_sync_at")?,
            earliest_purchased_at: row.try_get("earliest_purchased_at")?,
            latest_purchased_at: row.try_get("latest_purchased_at")?,
            credit_groups: product_credit_groups_from_raw_json(&raw_json),
            tags: product_tags_from_raw_json(&raw_json),
            custom_tags,
            download,
            owners,
        })
    }

    async fn product_owners(&self, work_id: &str) -> Result<Vec<ProductOwner>> {
        let rows = sqlx::query(
            "SELECT a.id, a.label, aw.purchased_at
             FROM account_works aw
             JOIN accounts a ON a.id = aw.account_id
             WHERE aw.work_id = ?1
                AND aw.is_current = 1
                AND a.enabled = 1
             ORDER BY lower(a.label) ASC, a.id ASC",
        )
        .bind(work_id)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| {
                Ok(ProductOwner {
                    account_id: row.try_get("id")?,
                    label: row.try_get("label")?,
                    purchased_at: row.try_get("purchased_at")?,
                })
            })
            .collect()
    }

    async fn count_products(&self, query: &ProductListQuery) -> Result<u64> {
        let mut builder = product_query(&query.language_priority);
        builder.push(
            "SELECT COUNT(*) AS count FROM (
                 SELECT w.work_id
                 FROM named_works w
                 WHERE 1 = 1",
        );

        push_product_visibility_filter(&mut builder, query);
        push_product_filters(&mut builder, query);
        builder.push(" GROUP BY w.work_id)");

        let row = builder.build().fetch_one(&self.pool).await?;
        let count: i64 = row.try_get("count")?;

        Ok(count as u64)
    }

    async fn fetch_product_page(&self, query: &ProductListQuery) -> Result<Vec<ProductListItem>> {
        let mut builder = product_query(&query.language_priority);
        builder.push(
            ", visible_works AS (
                 SELECT
                    w.work_id,
                    lower(w.title) AS sort_title,
                    COALESCE(w.published_at, '') AS sort_published_at,
                    (
                        SELECT MIN(owned_aw.purchased_at)
                        FROM account_works owned_aw
                        JOIN accounts owned_a ON owned_a.id = owned_aw.account_id
                        WHERE owned_aw.work_id = w.work_id
                            AND owned_aw.is_current = 1
                            AND owned_a.enabled = 1
                    ) AS earliest_purchased_at,
                    (
                        SELECT MAX(owned_aw.purchased_at)
                        FROM account_works owned_aw
                        JOIN accounts owned_a ON owned_a.id = owned_aw.account_id
                        WHERE owned_aw.work_id = w.work_id
                            AND owned_aw.is_current = 1
                            AND owned_a.enabled = 1
                    ) AS latest_purchased_at
                 FROM named_works w
                 WHERE 1 = 1",
        );

        push_product_visibility_filter(&mut builder, query);
        push_product_filters(&mut builder, query);
        builder.push(" GROUP BY w.work_id ORDER BY ");
        push_product_sort(&mut builder, query.sort);
        builder.push(" LIMIT ");
        builder.push_bind(i64::from(query.limit));
        builder.push(" OFFSET ");
        builder.push_bind(i64::from(query.offset));
        builder.push(
            ")
             SELECT
                w.work_id,
                w.title,
                w.maker_name,
                w.work_type,
                w.age_category,
                w.thumbnail_url,
                w.published_at,
                w.updated_at,
                w.raw_json,
                vw.earliest_purchased_at,
                vw.latest_purchased_at,
                wd.status AS download_status,
                wd.local_path AS download_local_path,
                wd.staging_path AS download_staging_path,
                wd.unpack_policy AS download_unpack_policy,
                wd.bytes_received AS download_bytes_received,
                wd.bytes_total AS download_bytes_total,
                wd.error_code AS download_error_code,
                wd.error_message AS download_error_message,
                wd.started_at AS download_started_at,
                wd.completed_at AS download_completed_at,
                wd.updated_at AS download_updated_at,
                a.id AS account_id,
                a.label AS account_label,
                aw.purchased_at
             FROM visible_works vw
             JOIN named_works w ON w.work_id = vw.work_id
             LEFT JOIN work_downloads wd ON wd.work_id = w.work_id
             LEFT JOIN account_works aw ON aw.work_id = w.work_id AND aw.is_current = 1
             LEFT JOIN accounts a ON a.id = aw.account_id AND a.enabled = 1
             WHERE a.id IS NOT NULL OR NOT EXISTS (
                SELECT 1
                FROM account_works visible_aw
                JOIN accounts visible_a ON visible_a.id = visible_aw.account_id
                WHERE visible_aw.work_id = w.work_id
                    AND visible_aw.is_current = 1
                    AND visible_a.enabled = 1
             )
             ORDER BY ",
        );
        push_outer_product_sort(&mut builder, query.sort);
        builder.push(", lower(a.label) ASC, aw.account_id ASC");

        let rows = builder.build().fetch_all(&self.pool).await?;
        let mut products = Vec::<ProductListItem>::new();

        for row in rows {
            let work_id: String = row.try_get("work_id")?;
            let raw_json: String = row.try_get("raw_json")?;
            let owner = row
                .try_get::<Option<String>, _>("account_id")?
                .map(|account_id| {
                    Ok::<_, StorageError>(ProductOwner {
                        account_id,
                        label: row.try_get("account_label")?,
                        purchased_at: row.try_get("purchased_at")?,
                    })
                })
                .transpose()?;

            if let Some(product) = products
                .last_mut()
                .filter(|product| product.work_id == work_id)
            {
                if let Some(owner) = owner {
                    product.owners.push(owner);
                }
                continue;
            }

            products.push(ProductListItem {
                work_id,
                title: row.try_get("title")?,
                maker_name: row.try_get("maker_name")?,
                work_type: row.try_get("work_type")?,
                age_category: row.try_get("age_category")?,
                thumbnail_url: row.try_get("thumbnail_url")?,
                content_size_bytes: product_content_size_from_raw_json(&raw_json),
                published_at: row.try_get("published_at")?,
                updated_at: row.try_get("updated_at")?,
                earliest_purchased_at: row.try_get("earliest_purchased_at")?,
                latest_purchased_at: row.try_get("latest_purchased_at")?,
                credit_groups: product_credit_groups_from_raw_json(&raw_json),
                custom_tags: Vec::new(),
                download: work_download_state_from_product_row(&row)?,
                owners: owner
                    .map(|owner| vec![owner])
                    .unwrap_or_else(|| vec![local_product_owner()]),
            });
        }

        let work_ids = products
            .iter()
            .map(|product| product.work_id.clone())
            .collect::<Vec<_>>();
        let mut tags_by_work_id = self.work_custom_tags_for_work_ids(&work_ids).await?;

        for product in &mut products {
            product.custom_tags = tags_by_work_id.remove(&product.work_id).unwrap_or_default();
        }

        Ok(products)
    }

    async fn work_custom_tags_for_work_ids(
        &self,
        work_ids: &[String],
    ) -> Result<BTreeMap<String, Vec<ProductCustomTag>>> {
        if work_ids.is_empty() {
            return Ok(BTreeMap::new());
        }

        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT work_id, name
             FROM work_custom_tags
             WHERE work_id IN (",
        );

        for (index, work_id) in work_ids.iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            builder.push_bind(work_id);
        }

        builder.push(") ORDER BY work_id ASC, lower(name) ASC, name ASC");

        let rows = builder.build().fetch_all(&self.pool).await?;
        let mut tags_by_work_id = BTreeMap::<String, Vec<ProductCustomTag>>::new();

        for row in rows {
            let work_id: String = row.try_get("work_id")?;
            let name: String = row.try_get("name")?;

            tags_by_work_id
                .entry(work_id)
                .or_default()
                .push(ProductCustomTag { name });
        }

        Ok(tags_by_work_id)
    }
}

pub struct WriteTransaction<'storage> {
    transaction: Option<Transaction<'storage, Sqlite>>,
}

impl WriteTransaction<'_> {
    pub async fn execute(&mut self, sql: &'static str) -> Result<SqliteQueryResult> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        Ok(sqlx::query(sql).execute(&mut **transaction).await?)
    }

    pub async fn commit(mut self) -> Result<()> {
        let transaction = self
            .transaction
            .take()
            .ok_or(StorageError::TransactionFinished)?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn rollback(mut self) -> Result<()> {
        let transaction = self
            .transaction
            .take()
            .ok_or(StorageError::TransactionFinished)?;
        transaction.rollback().await?;
        Ok(())
    }

    async fn set_setting(&mut self, key: &str, value: Option<&str>) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        match value {
            Some(value) => {
                sqlx::query(
                    "INSERT INTO app_settings (key, value, updated_at)
                     VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
                     ON CONFLICT(key) DO UPDATE SET
                        value = excluded.value,
                        updated_at = excluded.updated_at",
                )
                .bind(key)
                .bind(value)
                .execute(&mut **transaction)
                .await?;
            }
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = ?1")
                    .bind(key)
                    .execute(&mut **transaction)
                    .await?;
            }
        }

        Ok(())
    }

    pub async fn upsert_account(&mut self, account: &AccountUpsert) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO accounts (
                id, label, customer_id, enabled, created_at, updated_at
             )
             VALUES (
                ?1, ?2, ?3, ?4,
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             )
             ON CONFLICT(id) DO UPDATE SET
                label = excluded.label,
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
        )
        .bind(&account.id)
        .bind(&account.label)
        .bind(&account.customer_id)
        .bind(bool_to_i64(account.enabled))
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    pub async fn set_account_enabled(&mut self, account_id: &str, enabled: bool) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        let result = sqlx::query(
            "UPDATE accounts
             SET enabled = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1",
        )
        .bind(account_id)
        .bind(bool_to_i64(enabled))
        .execute(&mut **transaction)
        .await?;

        ensure_changed(result, "account", account_id)
    }

    pub async fn delete_account(&mut self, account_id: &str) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        let result = sqlx::query("DELETE FROM accounts WHERE id = ?1")
            .bind(account_id)
            .execute(&mut **transaction)
            .await?;

        ensure_changed(result, "account", account_id)
    }

    pub async fn record_account_login(
        &mut self,
        account_id: &str,
        logged_in_at: &str,
    ) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        let result = sqlx::query(
            "UPDATE accounts
             SET last_login_at = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1",
        )
        .bind(account_id)
        .bind(logged_in_at)
        .execute(&mut **transaction)
        .await?;

        ensure_changed(result, "account", account_id)
    }

    pub async fn commit_account_sync(&mut self, sync: &AccountSyncCommit) -> Result<()> {
        self.ensure_account_exists(&sync.account_id).await?;
        self.insert_sync_run(
            &sync.sync_run_id,
            &sync.account_id,
            SyncRunStatus::Completed,
            &sync.started_at,
            Some(&sync.completed_at),
            None,
            None,
        )
        .await?;

        for work in &sync.works {
            self.upsert_work(work).await?;
        }

        for account_work in &sync.account_works {
            self.upsert_account_work(
                &sync.account_id,
                account_work,
                &sync.sync_run_id,
                &sync.completed_at,
            )
            .await?;
        }

        self.mark_account_works_not_seen_in_sync(&sync.account_id, &sync.sync_run_id)
            .await?;
        self.record_account_sync_completed(&sync.account_id, &sync.completed_at)
            .await?;

        Ok(())
    }

    pub async fn record_sync_failure(&mut self, failure: &SyncFailure) -> Result<()> {
        self.ensure_account_exists(&failure.account_id).await?;
        self.insert_sync_run(
            &failure.sync_run_id,
            &failure.account_id,
            SyncRunStatus::Failed,
            &failure.started_at,
            Some(&failure.completed_at),
            failure.error_code.as_deref(),
            failure.error_message.as_deref(),
        )
        .await
    }

    pub async fn record_sync_cancellation(
        &mut self,
        cancellation: &SyncCancellation,
    ) -> Result<()> {
        self.ensure_account_exists(&cancellation.account_id).await?;
        self.insert_sync_run(
            &cancellation.sync_run_id,
            &cancellation.account_id,
            SyncRunStatus::Cancelled,
            &cancellation.started_at,
            Some(&cancellation.completed_at),
            Some("cancelled"),
            None,
        )
        .await
    }

    pub async fn save_work_download(&mut self, download: &WorkDownloadUpdate) -> Result<()> {
        self.ensure_work_exists(&download.work_id).await?;
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO work_downloads (
                work_id, status, local_path, staging_path, unpack_policy,
                bytes_received, bytes_total, error_code, error_message,
                started_at, completed_at, updated_at
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(work_id) DO UPDATE SET
                status = excluded.status,
                local_path = excluded.local_path,
                staging_path = excluded.staging_path,
                unpack_policy = excluded.unpack_policy,
                bytes_received = excluded.bytes_received,
                bytes_total = excluded.bytes_total,
                error_code = excluded.error_code,
                error_message = excluded.error_message,
                started_at = excluded.started_at,
                completed_at = excluded.completed_at,
                updated_at = excluded.updated_at",
        )
        .bind(&download.work_id)
        .bind(download.status.as_str())
        .bind(&download.local_path)
        .bind(&download.staging_path)
        .bind(&download.unpack_policy)
        .bind(u64_to_i64(
            download.bytes_received,
            "work_downloads.bytes_received",
        )?)
        .bind(
            download
                .bytes_total
                .map(|value| u64_to_i64(value, "work_downloads.bytes_total"))
                .transpose()?,
        )
        .bind(&download.error_code)
        .bind(&download.error_message)
        .bind(&download.started_at)
        .bind(&download.completed_at)
        .bind(&download.updated_at)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    pub async fn delete_work_download(&mut self, work_id: &str) -> Result<()> {
        self.ensure_work_exists(work_id).await?;
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query("DELETE FROM work_downloads WHERE work_id = ?1")
            .bind(work_id)
            .execute(&mut **transaction)
            .await?;

        Ok(())
    }

    async fn set_work_hidden(&mut self, work_id: &str, hidden: bool) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;
        let result = sqlx::query("UPDATE works SET hidden = ?2 WHERE work_id = ?1")
            .bind(work_id)
            .bind(bool_to_i64(hidden))
            .execute(&mut **transaction)
            .await?;
        ensure_changed(result, "work", work_id)
    }

    pub async fn set_work_custom_tags(&mut self, work_id: &str, tags: &[String]) -> Result<()> {
        self.ensure_work_exists(work_id).await?;
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query("DELETE FROM work_custom_tags WHERE work_id = ?1")
            .bind(work_id)
            .execute(&mut **transaction)
            .await?;

        for tag in tags {
            sqlx::query(
                "INSERT INTO work_custom_tags (
                    work_id, name, normalized_name, created_at, updated_at
                 )
                 VALUES (
                    ?1, ?2, ?3,
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 )",
            )
            .bind(work_id)
            .bind(tag)
            .bind(normalize_custom_tag_key(tag))
            .execute(&mut **transaction)
            .await?;
        }

        Ok(())
    }

    async fn insert_work_download_if_missing(
        &mut self,
        download: &WorkDownloadUpdate,
    ) -> Result<()> {
        self.ensure_work_exists(&download.work_id).await?;
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO work_downloads (
                work_id, status, local_path, staging_path, unpack_policy,
                bytes_received, bytes_total, error_code, error_message,
                started_at, completed_at, updated_at
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(work_id) DO NOTHING",
        )
        .bind(&download.work_id)
        .bind(download.status.as_str())
        .bind(&download.local_path)
        .bind(&download.staging_path)
        .bind(&download.unpack_policy)
        .bind(u64_to_i64(
            download.bytes_received,
            "work_downloads.bytes_received",
        )?)
        .bind(
            download
                .bytes_total
                .map(|value| u64_to_i64(value, "work_downloads.bytes_total"))
                .transpose()?,
        )
        .bind(&download.error_code)
        .bind(&download.error_message)
        .bind(&download.started_at)
        .bind(&download.completed_at)
        .bind(&download.updated_at)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn ensure_account_exists(&mut self, account_id: &str) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;
        let row = sqlx::query("SELECT 1 FROM accounts WHERE id = ?1")
            .bind(account_id)
            .fetch_optional(&mut **transaction)
            .await?;

        if row.is_some() {
            Ok(())
        } else {
            Err(StorageError::NotFound {
                entity: "account",
                id: account_id.to_owned(),
            })
        }
    }

    async fn ensure_work_exists(&mut self, work_id: &str) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;
        let row = sqlx::query("SELECT 1 FROM works WHERE work_id = ?1")
            .bind(work_id)
            .fetch_optional(&mut **transaction)
            .await?;

        if row.is_some() {
            Ok(())
        } else {
            Err(StorageError::NotFound {
                entity: "work",
                id: work_id.to_owned(),
            })
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn insert_sync_run(
        &mut self,
        sync_run_id: &str,
        account_id: &str,
        status: SyncRunStatus,
        started_at: &str,
        completed_at: Option<&str>,
        error_code: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO sync_runs (
                id, account_id, status, started_at, completed_at, error_code,
                error_message
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(sync_run_id)
        .bind(account_id)
        .bind(status.as_str())
        .bind(started_at)
        .bind(completed_at)
        .bind(error_code)
        .bind(error_message)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn upsert_work(&mut self, work: &CachedWork) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO works (
                work_id, title_json, maker_id, maker_json,
                work_type, age_category, thumbnail_url, registered_at,
                published_at, updated_at, raw_json, last_detail_sync_at
             )
             VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12
             )
             ON CONFLICT(work_id) DO UPDATE SET
                title_json = excluded.title_json,
                maker_id = excluded.maker_id,
                maker_json = excluded.maker_json,
                work_type = excluded.work_type,
                age_category = excluded.age_category,
                thumbnail_url = excluded.thumbnail_url,
                registered_at = excluded.registered_at,
                published_at = excluded.published_at,
                updated_at = excluded.updated_at,
                raw_json = excluded.raw_json,
                last_detail_sync_at = excluded.last_detail_sync_at",
        )
        .bind(&work.work_id)
        .bind(&work.title_json)
        .bind(&work.maker_id)
        .bind(&work.maker_json)
        .bind(&work.work_type)
        .bind(&work.age_category)
        .bind(&work.thumbnail_url)
        .bind(&work.registered_at)
        .bind(&work.published_at)
        .bind(&work.updated_at)
        .bind(&work.raw_json)
        .bind(&work.last_detail_sync_at)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn insert_work_if_missing(&mut self, work: &CachedWork) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO works (
                work_id, title_json, maker_id, maker_json,
                work_type, age_category, thumbnail_url, registered_at,
                published_at, updated_at, raw_json, last_detail_sync_at
             )
             VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12
             )
             ON CONFLICT(work_id) DO NOTHING",
        )
        .bind(&work.work_id)
        .bind(&work.title_json)
        .bind(&work.maker_id)
        .bind(&work.maker_json)
        .bind(&work.work_type)
        .bind(&work.age_category)
        .bind(&work.thumbnail_url)
        .bind(&work.registered_at)
        .bind(&work.published_at)
        .bind(&work.updated_at)
        .bind(&work.raw_json)
        .bind(&work.last_detail_sync_at)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn upsert_account_work(
        &mut self,
        account_id: &str,
        account_work: &AccountWork,
        sync_run_id: &str,
        seen_at: &str,
    ) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "INSERT INTO account_works (
                account_id, work_id, purchased_at, first_seen_at, last_seen_at,
                last_seen_sync_run_id, is_current
             )
             VALUES (?1, ?2, ?3, ?4, ?4, ?5, 1)
             ON CONFLICT(account_id, work_id) DO UPDATE SET
                purchased_at = excluded.purchased_at,
                last_seen_at = excluded.last_seen_at,
                last_seen_sync_run_id = excluded.last_seen_sync_run_id,
                is_current = 1",
        )
        .bind(account_id)
        .bind(&account_work.work_id)
        .bind(&account_work.purchased_at)
        .bind(seen_at)
        .bind(sync_run_id)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn mark_account_works_not_seen_in_sync(
        &mut self,
        account_id: &str,
        sync_run_id: &str,
    ) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        sqlx::query(
            "UPDATE account_works
             SET is_current = 0
             WHERE account_id = ?1
               AND is_current = 1
               AND (
                    last_seen_sync_run_id IS NULL
                    OR last_seen_sync_run_id <> ?2
               )",
        )
        .bind(account_id)
        .bind(sync_run_id)
        .execute(&mut **transaction)
        .await?;

        Ok(())
    }

    async fn record_account_sync_completed(
        &mut self,
        account_id: &str,
        completed_at: &str,
    ) -> Result<()> {
        let transaction = self
            .transaction
            .as_mut()
            .ok_or(StorageError::TransactionFinished)?;

        let result = sqlx::query(
            "UPDATE accounts
             SET last_sync_at = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1",
        )
        .bind(account_id)
        .bind(completed_at)
        .execute(&mut **transaction)
        .await?;

        ensure_changed(result, "account", account_id)
    }
}

fn account_from_row(row: sqlx::sqlite::SqliteRow) -> Result<Account> {
    Ok(Account {
        id: row.try_get("id")?,
        label: row.try_get("label")?,
        customer_id: row.try_get("customer_id")?,
        enabled: i64_to_bool(row.try_get("enabled")?, "accounts.enabled")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        last_login_at: row.try_get("last_login_at")?,
        last_sync_at: row.try_get("last_sync_at")?,
    })
}

fn sync_run_from_row(row: sqlx::sqlite::SqliteRow) -> Result<SyncRun> {
    let status: String = row.try_get("status")?;

    Ok(SyncRun {
        id: row.try_get("id")?,
        account_id: row.try_get("account_id")?,
        status: SyncRunStatus::from_str(&status)?,
        started_at: row.try_get("started_at")?,
        completed_at: row.try_get("completed_at")?,
        error_code: row.try_get("error_code")?,
        error_message: row.try_get("error_message")?,
    })
}

fn work_download_state_from_row(row: sqlx::sqlite::SqliteRow) -> Result<WorkDownloadState> {
    let status: String = row.try_get("status")?;

    Ok(WorkDownloadState {
        status: WorkDownloadStatus::from_storage_value(&status)?,
        local_path: row.try_get("local_path")?,
        staging_path: row.try_get("staging_path")?,
        unpack_policy: row.try_get("unpack_policy")?,
        bytes_received: i64_to_u64(
            row.try_get("bytes_received")?,
            "work_downloads.bytes_received",
        )?,
        bytes_total: row
            .try_get::<Option<i64>, _>("bytes_total")?
            .map(|value| i64_to_u64(value, "work_downloads.bytes_total"))
            .transpose()?,
        error_code: row.try_get("error_code")?,
        error_message: row.try_get("error_message")?,
        started_at: row.try_get("started_at")?,
        completed_at: row.try_get("completed_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

fn work_download_state_from_product_row(
    row: &sqlx::sqlite::SqliteRow,
) -> Result<WorkDownloadState> {
    let Some(status) = row.try_get::<Option<String>, _>("download_status")? else {
        return Ok(WorkDownloadState::default());
    };

    Ok(WorkDownloadState {
        status: WorkDownloadStatus::from_storage_value(&status)?,
        local_path: row.try_get("download_local_path")?,
        staging_path: row.try_get("download_staging_path")?,
        unpack_policy: row.try_get("download_unpack_policy")?,
        bytes_received: i64_to_u64(
            row.try_get("download_bytes_received")?,
            "work_downloads.bytes_received",
        )?,
        bytes_total: row
            .try_get::<Option<i64>, _>("download_bytes_total")?
            .map(|value| i64_to_u64(value, "work_downloads.bytes_total"))
            .transpose()?,
        error_code: row.try_get("download_error_code")?,
        error_message: row.try_get("download_error_message")?,
        started_at: row.try_get("download_started_at")?,
        completed_at: row.try_get("download_completed_at")?,
        updated_at: row.try_get("download_updated_at")?,
    })
}

fn push_product_visibility_filter(builder: &mut QueryBuilder<Sqlite>, query: &ProductListQuery) {
    let account_ids = product_account_ids(query);

    builder
        .push(" AND w.hidden = ")
        .push_bind(bool_to_i64(query.hidden_only));
    builder.push(" AND (");
    push_product_owned_condition(builder, &account_ids);

    if account_ids.is_empty() {
        builder.push(" OR ");
        push_product_has_download_condition(builder);
    }

    builder.push(")");
}

fn push_product_filters(builder: &mut QueryBuilder<Sqlite>, query: &ProductListQuery) {
    push_product_filters_internal(builder, query, true, true);
}

fn push_product_filters_internal(
    builder: &mut QueryBuilder<Sqlite>,
    query: &ProductListQuery,
    include_maker_filter: bool,
    include_custom_tag_filters: bool,
) {
    builder.push(
        " AND COALESCE(
            CASE
                WHEN json_valid(w.raw_json) THEN json_extract(w.raw_json, '$.detail_status')
            END,
            ''
        ) <> ",
    );
    builder.push_bind(MISSING_WORK_DETAIL_STATUS);

    let age_categories = product_age_categories(query);
    if !age_categories.is_empty() {
        builder.push(" AND w.age_category IN (");
        for (index, age_category) in age_categories.iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            builder.push_bind(age_category.as_storage_value());
        }
        builder.push(")");
    }

    let type_groups = product_type_groups(query);
    if !type_groups.is_empty() {
        builder.push(" AND ");
        builder.push(product_type_group_case_sql());
        builder.push(" IN (");
        for (index, type_group) in type_groups.iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            builder.push_bind(type_group.as_storage_value());
        }
        builder.push(")");
    }

    let source_groups = product_source_groups(query);
    if !source_groups.is_empty() && source_groups.len() < 2 {
        builder.push(" AND (");
        for (index, source_group) in source_groups.iter().enumerate() {
            if index > 0 {
                builder.push(" OR ");
            }

            match source_group {
                ProductSourceGroup::Owned => push_product_owned_condition(builder, &[]),
                ProductSourceGroup::LocalOnly => push_product_local_only_condition(builder),
            }
        }
        builder.push(")");
    }

    let maker_keys = product_maker_keys(query);
    if include_maker_filter && !maker_keys.is_empty() {
        builder.push(" AND w.maker_key IN (");
        for (index, maker_key) in maker_keys.iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            builder.push_bind((*maker_key).to_owned());
        }
        builder.push(")");
    }

    if include_custom_tag_filters {
        let custom_tag_names = product_custom_tag_names(query);
        if !custom_tag_names.is_empty() {
            builder.push(
                " AND EXISTS (
                    SELECT 1
                    FROM work_custom_tags include_wct
                    WHERE include_wct.work_id = w.work_id
                        AND include_wct.normalized_name IN (",
            );
            for (index, custom_tag_name) in custom_tag_names.iter().enumerate() {
                if index > 0 {
                    builder.push(", ");
                }
                builder.push_bind(custom_tag_name);
            }
            builder.push("))");
        }

        let excluded_custom_tag_names = product_excluded_custom_tag_names(query);
        if !excluded_custom_tag_names.is_empty() {
            builder.push(
                " AND NOT EXISTS (
                    SELECT 1
                    FROM work_custom_tags exclude_wct
                    WHERE exclude_wct.work_id = w.work_id
                        AND exclude_wct.normalized_name IN (",
            );
            for (index, custom_tag_name) in excluded_custom_tag_names.iter().enumerate() {
                if index > 0 {
                    builder.push(", ");
                }
                builder.push_bind(custom_tag_name);
            }
            builder.push("))");
        }
    }

    if let Some(search) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let pattern = format!("%{}%", escape_like(search));
        builder.push(
            " AND (
                w.work_id LIKE ",
        );
        builder.push_bind(pattern.clone());
        builder.push(" ESCAPE '\\'");
        for column in ["w.title_json", "w.maker_json"] {
            builder.push(" OR EXISTS (SELECT 1 FROM json_each(");
            push_valid_name_map(builder, column);
            builder.push(") AS name WHERE name.type = 'text' AND trim(name.value) <> '' AND name.value LIKE ");
            builder.push_bind(pattern.clone());
            builder.push(" ESCAPE '\\')");
        }
        builder.push(
            " OR EXISTS (
                    SELECT 1
                    FROM json_each(
                        CASE
                            WHEN json_valid(w.raw_json) THEN w.raw_json
                            ELSE '{\"tags\":[]}'
                        END,
                        '$.tags'
                    ) AS tag
                    WHERE json_extract(tag.value, '$.name') LIKE ",
        );
        builder.push_bind(pattern.clone());
        builder.push(
            " ESCAPE '\\')
                OR EXISTS (
                    SELECT 1
                    FROM work_custom_tags search_wct
                    WHERE search_wct.work_id = w.work_id
                        AND search_wct.name LIKE ",
        );
        builder.push_bind(pattern);
        builder.push(" ESCAPE '\\')");

        if search_matches_local_only_source(search) {
            builder.push(" OR ");
            push_product_local_only_condition(builder);
        }

        builder.push(")");
    }
}

fn push_product_owned_condition(builder: &mut QueryBuilder<Sqlite>, account_ids: &[&str]) {
    builder.push(
        "EXISTS (
            SELECT 1
            FROM account_works source_aw
            JOIN accounts source_a ON source_a.id = source_aw.account_id
            WHERE source_aw.work_id = w.work_id
                AND source_aw.is_current = 1
                AND source_a.enabled = 1",
    );

    if !account_ids.is_empty() {
        builder.push(" AND source_aw.account_id IN (");
        for (index, account_id) in account_ids.iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            builder.push_bind((*account_id).to_owned());
        }
        builder.push(")");
    }

    builder.push(")");
}

fn push_product_has_download_condition(builder: &mut QueryBuilder<Sqlite>) {
    builder.push(
        "EXISTS (
            SELECT 1
            FROM work_downloads source_wd
            WHERE source_wd.work_id = w.work_id
                AND source_wd.status = 'downloaded'
        )",
    );
}

fn push_product_local_only_condition(builder: &mut QueryBuilder<Sqlite>) {
    builder.push("(NOT ");
    push_product_owned_condition(builder, &[]);
    builder.push(" AND ");
    push_product_has_download_condition(builder);
    builder.push(")");
}

fn product_account_ids(query: &ProductListQuery) -> Vec<&str> {
    let mut ids = Vec::new();

    if let Some(account_id) = query.account_id.as_deref() {
        push_unique_str(&mut ids, account_id);
    }

    for account_id in &query.account_ids {
        push_unique_str(&mut ids, account_id);
    }

    ids
}

fn product_age_categories(query: &ProductListQuery) -> Vec<ProductAgeCategory> {
    let mut values = Vec::new();

    if let Some(age_category) = query.age_category {
        push_unique_copy(&mut values, age_category);
    }

    for age_category in &query.age_categories {
        push_unique_copy(&mut values, *age_category);
    }

    values
}

fn product_type_groups(query: &ProductListQuery) -> Vec<ProductTypeGroup> {
    let mut values = Vec::new();

    if let Some(type_group) = query.type_group {
        push_unique_copy(&mut values, type_group);
    }

    for type_group in &query.type_groups {
        push_unique_copy(&mut values, *type_group);
    }

    values
}

fn product_source_groups(query: &ProductListQuery) -> Vec<ProductSourceGroup> {
    let mut values = Vec::new();

    for source_group in &query.source_groups {
        push_unique_copy(&mut values, *source_group);
    }

    values
}

fn product_maker_keys(query: &ProductListQuery) -> Vec<&str> {
    let mut names = Vec::new();

    for maker_name in &query.maker_keys {
        let maker_name = maker_name.trim();
        if !maker_name.is_empty() {
            push_unique_str(&mut names, maker_name);
        }
    }

    names
}

fn product_custom_tag_names(query: &ProductListQuery) -> Vec<String> {
    normalize_custom_tags_for_filter(&query.custom_tag_names)
}

fn product_excluded_custom_tag_names(query: &ProductListQuery) -> Vec<String> {
    normalize_custom_tags_for_filter(&query.excluded_custom_tag_names)
}

fn search_matches_local_only_source(search: &str) -> bool {
    let normalized = search.trim().to_lowercase().replace(['_', '-'], " ");

    normalized.contains("local")
        || normalized.contains("not owned")
        || normalized.contains("notowned")
        || normalized.contains("unowned")
}

fn normalize_custom_tags_for_filter(tags: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();

    for tag in tags {
        let normalized = normalize_custom_tag_display(tag);

        if normalized.is_empty() {
            continue;
        }

        let key = normalize_custom_tag_key(&normalized);
        if seen.insert(key.clone()) {
            names.push(key);
        }
    }

    names
}

fn normalize_custom_tags(tags: &[String]) -> Result<Vec<String>> {
    let mut normalized_tags = Vec::new();
    let mut seen = BTreeSet::new();

    for tag in tags {
        let normalized = normalize_custom_tag_display(tag);

        if normalized.is_empty() {
            continue;
        }

        if normalized.chars().count() > CUSTOM_TAG_MAX_CHARS {
            return Err(StorageError::InvalidCustomTag {
                tag: normalized,
                reason: "maximum length is 64 characters",
            });
        }

        let key = normalize_custom_tag_key(&normalized);
        if seen.insert(key) {
            normalized_tags.push(normalized);
        }
    }

    normalized_tags.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| left.cmp(right))
    });

    Ok(normalized_tags)
}

fn normalize_custom_tag_display(tag: &str) -> String {
    tag.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_custom_tag_key(tag: &str) -> String {
    normalize_custom_tag_display(tag).to_lowercase()
}

fn push_unique_str<'a>(values: &mut Vec<&'a str>, value: &'a str) {
    if !values.contains(&value) {
        values.push(value);
    }
}

fn push_unique_copy<T>(values: &mut Vec<T>, value: T)
where
    T: Copy + PartialEq,
{
    if !values.contains(&value) {
        values.push(value);
    }
}

fn local_product_owner() -> ProductOwner {
    ProductOwner {
        account_id: LOCAL_PRODUCT_OWNER_ID.to_owned(),
        label: LOCAL_PRODUCT_OWNER_LABEL.to_owned(),
        purchased_at: None,
    }
}

fn cached_work_needs_local_metadata_hydration(
    work_id: &str,
    title: &str,
    maker_name: Option<&str>,
    raw_json: &str,
) -> bool {
    let parsed = serde_json::from_str::<serde_json::Value>(raw_json).ok();
    let detail_status = parsed
        .as_ref()
        .and_then(|value| value.get("detail_status"))
        .and_then(serde_json::Value::as_str);
    let source = parsed
        .as_ref()
        .and_then(|value| value.get("source"))
        .and_then(serde_json::Value::as_str);

    matches!(
        detail_status,
        Some("local_only") | Some(MISSING_WORK_DETAIL_STATUS)
    ) || source == Some("local_scan")
        || (maker_name.is_none() && title.trim().eq_ignore_ascii_case(work_id))
}

fn product_type_group_case_sql() -> &'static str {
    "CASE
        WHEN lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%vcm%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%voicecomic%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%vcomic%'
            THEN 'image'
        WHEN lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%sou%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%amt%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%mus%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%audio%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%voice%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%asmr%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%music%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%sound%'
            THEN 'audio'
        WHEN lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%mov%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%movie%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%video%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%anime%'
            THEN 'video'
        WHEN lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%gam%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%acn%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%adv%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%etc%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%pzl%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%qiz%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%sln%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%tbl%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%typ%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%game%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%rpg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%adv%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%action%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%acn%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%puzzle%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%puz%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%quiz%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%simulation%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%slg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%shooter%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%stg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%tabletop%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%typing%'
            THEN 'game'
        WHEN lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%cg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%adl%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%doh%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%dnv%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%icg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%imt%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%mng%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%scm%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%nre%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%ksv%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%icg%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%image%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%illust%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%comic%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%com%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%manga%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%mng%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%gekiga%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%pdf%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%novel%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%digitalnovel%'
            OR lower(replace(replace(replace(coalesce(w.work_type, ''), '_', ''), '-', ''), ' ', '')) LIKE '%book%'
            THEN 'image'
        ELSE 'other'
    END"
}

fn push_product_sort(builder: &mut QueryBuilder<Sqlite>, sort: ProductSort) {
    match sort {
        ProductSort::TitleAsc => {
            builder.push("sort_title ASC, w.work_id ASC");
        }
        ProductSort::LatestPurchaseDesc => {
            builder.push("latest_purchased_at DESC, sort_title ASC, w.work_id ASC");
        }
        ProductSort::PublishedAtDesc => {
            builder.push("sort_published_at DESC, sort_title ASC, w.work_id ASC");
        }
    }
}

fn push_outer_product_sort(builder: &mut QueryBuilder<Sqlite>, sort: ProductSort) {
    match sort {
        ProductSort::TitleAsc => {
            builder.push("vw.sort_title ASC, w.work_id ASC");
        }
        ProductSort::LatestPurchaseDesc => {
            builder.push("vw.latest_purchased_at DESC, vw.sort_title ASC, w.work_id ASC");
        }
        ProductSort::PublishedAtDesc => {
            builder.push("vw.sort_published_at DESC, vw.sort_title ASC, w.work_id ASC");
        }
    }
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for character in value.chars() {
        match character {
            '\\' | '%' | '_' => {
                escaped.push('\\');
                escaped.push(character);
            }
            _ => escaped.push(character),
        }
    }

    escaped
}

fn product_credit_groups_from_raw_json(raw_json: &str) -> Vec<ProductCreditGroup> {
    let Ok(work) = serde_json::from_str::<RawWorkCredits>(raw_json) else {
        return Vec::new();
    };

    let mut groups = credit_group_templates();

    let mut tags = work.tags;
    tags.sort_by(|left, right| {
        credit_sort_key(&left.class, &left.name).cmp(&credit_sort_key(&right.class, &right.name))
    });

    for tag in tags {
        let Some((kind, _label, _rank)) = credit_kind_label_and_rank(&tag.class) else {
            continue;
        };
        let name = tag.name.trim();

        if name.is_empty() {
            continue;
        }

        if let Some((_kind, _label, names)) = groups
            .iter_mut()
            .find(|(group_kind, _, _)| *group_kind == kind)
        {
            if !names.iter().any(|existing| existing.as_str() == name) {
                names.push(name.to_owned());
            }
        }
    }

    groups
        .into_iter()
        .filter_map(|(kind, label, names)| {
            if names.is_empty() {
                None
            } else {
                Some(ProductCreditGroup {
                    kind: kind.to_owned(),
                    label: label.to_owned(),
                    names,
                })
            }
        })
        .collect()
}

fn product_content_size_from_raw_json(raw_json: &str) -> Option<u64> {
    let value = serde_json::from_str::<serde_json::Value>(raw_json).ok()?;
    value
        .get("content_size")
        .or_else(|| value.get("contents_file_size"))
        .and_then(json_value_as_u64)
}

fn product_text_values_from_json(raw_json: &str) -> Vec<ProductTextValue> {
    let Ok(values) = serde_json::from_str::<BTreeMap<String, serde_json::Value>>(raw_json) else {
        return Vec::new();
    };

    values
        .into_iter()
        .filter_map(|(language, value)| {
            let value = value.as_str()?.trim();

            if value.is_empty() {
                None
            } else {
                Some(ProductTextValue {
                    language,
                    value: value.to_owned(),
                })
            }
        })
        .collect()
}

fn product_tags_from_raw_json(raw_json: &str) -> Vec<ProductTag> {
    let Ok(work) = serde_json::from_str::<RawWorkTags>(raw_json) else {
        return Vec::new();
    };

    let mut tags = work
        .tags
        .into_iter()
        .filter_map(|tag| {
            let class = tag.class.trim();
            let name = tag.name.trim();

            if class.is_empty() || name.is_empty() {
                None
            } else {
                Some(ProductTag {
                    class: class.to_owned(),
                    name: name.to_owned(),
                })
            }
        })
        .collect::<Vec<_>>();

    tags.sort_by(|left, right| {
        left.class
            .cmp(&right.class)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    tags.dedup();
    tags
}

fn json_value_as_u64(value: &serde_json::Value) -> Option<u64> {
    match value {
        serde_json::Value::Number(number) => number.as_u64(),
        serde_json::Value::String(value) => value.parse::<u64>().ok(),
        _ => None,
    }
}

fn credit_group_templates() -> Vec<(&'static str, &'static str, Vec<String>)> {
    vec![
        ("voice", "CV", Vec::new()),
        ("illust", "Illust", Vec::new()),
        ("scenario", "Scenario", Vec::new()),
        ("creator", "Creator", Vec::new()),
        ("music", "Music", Vec::new()),
        ("other", "Other", Vec::new()),
    ]
}

fn credit_sort_key(class: &str, name: &str) -> (u8, String) {
    let rank = credit_kind_label_and_rank(class)
        .map(|(_kind, _label, rank)| rank)
        .unwrap_or(u8::MAX);

    (rank, name.trim().to_lowercase())
}

fn credit_kind_label_and_rank(class: &str) -> Option<(&'static str, &'static str, u8)> {
    match class {
        "voice_by" => Some(("voice", "CV", 0)),
        "illust_by" => Some(("illust", "Illust", 1)),
        "scenario_by" => Some(("scenario", "Scenario", 2)),
        "created_by" => Some(("creator", "Creator", 3)),
        "music_by" => Some(("music", "Music", 4)),
        "other_by" => Some(("other", "Other", 5)),
        _ if class.ends_with("_by") => Some(("other", "Other", 6)),
        _ => None,
    }
}

#[derive(Debug, Deserialize)]
struct RawWorkCredits {
    #[serde(default)]
    tags: Vec<RawWorkCreditTag>,
}

#[derive(Debug, Deserialize)]
struct RawWorkTags {
    #[serde(default)]
    tags: Vec<RawWorkCreditTag>,
}

#[derive(Debug, Deserialize)]
struct RawWorkCreditTag {
    #[serde(rename = "class")]
    class: String,
    #[serde(rename = "name")]
    name: String,
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

fn i64_to_bool(value: i64, field: &'static str) -> Result<bool> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(StorageError::InvalidStoredValue {
            field,
            value: value.to_string(),
        }),
    }
}

fn u64_to_i64(value: u64, field: &'static str) -> Result<i64> {
    i64::try_from(value).map_err(|_| StorageError::InvalidStoredValue {
        field,
        value: value.to_string(),
    })
}

fn i64_to_u64(value: i64, field: &'static str) -> Result<u64> {
    u64::try_from(value).map_err(|_| StorageError::InvalidStoredValue {
        field,
        value: value.to_string(),
    })
}

fn ensure_changed(result: SqliteQueryResult, entity: &'static str, id: &str) -> Result<()> {
    if result.rows_affected() == 0 {
        Err(StorageError::NotFound {
            entity,
            id: id.to_owned(),
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    mod hidden_works;
    mod language_priority;
    mod localized_names;

    async fn migrated_storage() -> Result<Storage> {
        let storage = Storage::open_in_memory().await?;
        storage.run_migrations().await?;
        Ok(storage)
    }

    fn account(id: &str, label: &str) -> AccountUpsert {
        AccountUpsert {
            id: id.to_owned(),
            label: label.to_owned(),
            customer_id: format!("customer-{id}"),
            enabled: true,
        }
    }

    fn work(work_id: &str, title: &str, maker_name: &str, published_at: &str) -> CachedWork {
        work_with_age(work_id, title, maker_name, published_at, "all")
    }

    fn work_with_age(
        work_id: &str,
        title: &str,
        maker_name: &str,
        published_at: &str,
        age_category: &str,
    ) -> CachedWork {
        CachedWork {
            work_id: work_id.to_owned(),
            title_json: format!(r#"{{"ja_JP":"{title}"}}"#),
            maker_id: Some(format!("maker-{maker_name}")),
            maker_json: Some(format!(r#"{{"ja_JP":"{maker_name}"}}"#)),
            work_type: Some("SOU".to_owned()),
            age_category: Some(age_category.to_owned()),
            thumbnail_url: Some(format!("https://img.example.test/{work_id}.jpg")),
            registered_at: Some(published_at.to_owned()),
            published_at: Some(published_at.to_owned()),
            updated_at: Some(published_at.to_owned()),
            raw_json: format!(r#"{{"workno":"{work_id}"}}"#),
            last_detail_sync_at: "2026-05-09T00:00:00.000Z".to_owned(),
        }
    }

    fn work_with_type(
        work_id: &str,
        title: &str,
        maker_name: &str,
        published_at: &str,
        work_type: &str,
    ) -> CachedWork {
        CachedWork {
            work_type: Some(work_type.to_owned()),
            ..work(work_id, title, maker_name, published_at)
        }
    }

    fn work_with_raw_json(
        work_id: &str,
        title: &str,
        maker_name: &str,
        published_at: &str,
        raw_json: &str,
    ) -> CachedWork {
        CachedWork {
            raw_json: raw_json.to_owned(),
            ..work(work_id, title, maker_name, published_at)
        }
    }

    fn account_work(work_id: &str, purchased_at: &str) -> AccountWork {
        AccountWork {
            work_id: work_id.to_owned(),
            purchased_at: Some(purchased_at.to_owned()),
        }
    }

    fn sync_commit(
        account_id: &str,
        sync_run_id: &str,
        works: Vec<CachedWork>,
        account_works: Vec<AccountWork>,
    ) -> AccountSyncCommit {
        AccountSyncCommit {
            sync_run_id: sync_run_id.to_owned(),
            account_id: account_id.to_owned(),
            started_at: "2026-05-09T00:00:00.000Z".to_owned(),
            completed_at: "2026-05-09T00:01:00.000Z".to_owned(),
            works,
            account_works,
        }
    }

    #[tokio::test]
    async fn runs_embedded_migrations_once() -> Result<()> {
        let storage = Storage::open_in_memory().await?;

        storage.run_migrations().await?;
        storage.run_migrations().await?;

        let migration_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&storage.pool)
            .await?;

        assert_eq!(migration_count, 9);

        Ok(())
    }

    #[tokio::test]
    async fn upgrade_resets_only_accounts_and_preserves_local_library() -> Result<()> {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("upgrade.sqlite");
        let storage = Storage::open(&path).await?;
        // These five embedded migrations are unchanged from the v3.2.2 release.
        // Run the actual SQLx migration runner to retain real checksums/history.
        let legacy = Migrator::with_migrations(
            MIGRATOR
                .iter()
                .filter(|migration| migration.version <= 20260512000000)
                .cloned()
                .collect(),
        );
        assert_eq!(legacy.iter().count(), 5);
        legacy.run(&storage.pool).await?;
        let legacy_history: Vec<(i64, Vec<u8>)> =
            sqlx::query_as("SELECT version, checksum FROM _sqlx_migrations ORDER BY version")
                .fetch_all(&storage.pool)
                .await?;
        let recovery_table_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'download_finalizations'",
        )
        .fetch_one(&storage.pool)
        .await?;
        assert_eq!(recovery_table_count, 0);

        let settings = storage
            .save_app_settings_patch(&AppSettingsPatch {
                library_root: Some("/fixture/library".to_owned()),
                download_root: Some("/fixture/staging".to_owned()),
                ..Default::default()
            })
            .await?;
        sqlx::query("INSERT INTO accounts(id,label,login_name,credential_ref) VALUES ('upgrade','Upgrade','old','old-ref')").execute(&storage.pool).await?;
        // Seed the old schema directly: current writes intentionally no longer
        // populate the scalar name columns required by the legacy schema.
        sqlx::raw_sql(
            r#"INSERT INTO works (work_id, title, title_json, maker_name, maker_json, published_at, raw_json, last_detail_sync_at)
               VALUES ('RJ000001', '既存の作品', '{"ja_JP":"既存の作品"}', 'Maker', '{"ja_JP":"Maker"}', '2026-05-01', '{}', '2026-05-26');
               INSERT INTO sync_runs (id, account_id, status, started_at, completed_at)
               VALUES ('upgrade-sync', 'upgrade', 'completed', '2026-05-26', '2026-05-26');
               INSERT INTO account_works (account_id, work_id, purchased_at, first_seen_at, last_seen_at, last_seen_sync_run_id)
               VALUES ('upgrade', 'RJ000001', '2026-05-02', '2026-05-26', '2026-05-26', 'upgrade-sync');"#,
        ).execute(&storage.pool).await?;
        storage
            .save_work_download(&WorkDownloadUpdate {
                work_id: "RJ000001".to_owned(),
                status: WorkDownloadStatus::Downloaded,
                local_path: Some("/fixture/library/手動フォルダー".to_owned()),
                staging_path: None,
                unpack_policy: "manual".to_owned(),
                bytes_received: 2048,
                bytes_total: Some(2048),
                error_code: None,
                error_message: None,
                started_at: Some("2026-05-26T00:00:00Z".to_owned()),
                completed_at: Some("2026-05-26T00:01:00Z".to_owned()),
                updated_at: "2026-05-26T00:01:00Z".to_owned(),
            })
            .await?;
        storage
            .set_work_custom_tags("RJ000001", &["保存済み".to_owned(), "Favorite".to_owned()])
            .await?;
        let mut detail = storage
            .product_detail("RJ000001", &LanguagePriority::default())
            .await?;
        assert_eq!(detail.owners.len(), 1);
        detail.owners = vec![local_product_owner()];
        detail.earliest_purchased_at = None;
        detail.latest_purchased_at = None;
        storage.pool.close().await;

        // Reopen as the new app would, migrate twice, and reopen again to check persistence.
        let storage = Storage::open(&path).await?;
        storage.run_migrations().await?;
        storage.run_migrations().await?;
        storage.pool.close().await;
        let storage = Storage::open(&path).await?;
        assert_eq!(storage.app_settings().await?, settings);
        assert!(storage.accounts().await?.is_empty());
        assert_eq!(
            storage
                .product_detail("RJ000001", &LanguagePriority::default())
                .await?,
            detail
        );
        assert!(storage.sync_runs_for_account("upgrade").await?.is_empty());
        storage.save_account(&account("new", "New")).await?;
        storage.run_migrations().await?;
        assert_eq!(storage.accounts().await?.len(), 1);
        let upgraded_history: Vec<(i64, Vec<u8>)> = sqlx::query_as(
            "SELECT version, checksum FROM _sqlx_migrations WHERE version <= 20260512000000 ORDER BY version",
        )
        .fetch_all(&storage.pool)
        .await?;
        assert_eq!(upgraded_history, legacy_history);
        assert_eq!(storage.download_finalization("RJ000001").await?, None);
        let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
            .fetch_one(&storage.pool)
            .await?;
        assert_eq!(integrity, "ok");
        let violations = sqlx::query("PRAGMA foreign_key_check")
            .fetch_all(&storage.pool)
            .await?;
        assert!(violations.is_empty());

        let recovery = DownloadFinalization {
            work_id: "RJ000001".to_owned(),
            operation_id: "upgrade-recovery".to_owned(),
            staging_path: "/fixture/staging/RJ000001".to_owned(),
            final_path: "/fixture/library/RJ000001".to_owned(),
            old_path: detail.download.local_path,
            temporary_path: "/fixture/library/.dm-finalize-upgrade".to_owned(),
            committed: false,
        };
        storage.begin_download_finalization(&recovery).await?;
        assert_eq!(
            storage.download_finalization("RJ000001").await?,
            Some(recovery.clone())
        );
        storage
            .clear_download_finalization(&recovery.work_id, &recovery.operation_id)
            .await?;
        assert_eq!(storage.download_finalization("RJ000001").await?, None);
        storage.pool.close().await;
        Ok(())
    }

    #[tokio::test]
    async fn commits_write_transaction() -> Result<()> {
        let storage = migrated_storage().await?;

        let mut transaction = storage.begin_write().await?;
        transaction
            .execute("CREATE TABLE tx_test (id INTEGER PRIMARY KEY, value TEXT NOT NULL)")
            .await?;
        transaction
            .execute("INSERT INTO tx_test (value) VALUES ('committed')")
            .await?;
        transaction.commit().await?;

        let value: String = sqlx::query_scalar("SELECT value FROM tx_test WHERE id = 1")
            .fetch_one(&storage.pool)
            .await?;

        assert_eq!(value, "committed");

        Ok(())
    }

    #[tokio::test]
    async fn rolls_back_write_transaction() -> Result<()> {
        let storage = migrated_storage().await?;

        let mut transaction = storage.begin_write().await?;
        transaction
            .execute("CREATE TABLE tx_test (id INTEGER PRIMARY KEY, value TEXT NOT NULL)")
            .await?;
        transaction.commit().await?;

        let mut transaction = storage.begin_write().await?;
        transaction
            .execute("INSERT INTO tx_test (value) VALUES ('rolled back')")
            .await?;
        transaction.rollback().await?;

        let row = sqlx::query("SELECT COUNT(*) AS count FROM tx_test")
            .fetch_one(&storage.pool)
            .await?;
        let count: i64 = row.try_get("count")?;

        assert_eq!(count, 0);

        Ok(())
    }

    #[tokio::test]
    async fn opens_file_database_and_creates_it_if_missing() -> Result<()> {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("storage.sqlite");

        let storage = Storage::open(&path).await?;
        storage.run_migrations().await?;
        drop(storage);

        assert!(path.exists());

        Ok(())
    }

    #[tokio::test]
    async fn reads_empty_app_settings_by_default() -> Result<()> {
        let storage = migrated_storage().await?;

        assert_eq!(storage.app_settings().await?, AppSettings::default());

        Ok(())
    }

    #[tokio::test]
    async fn saves_app_settings_in_one_transaction() -> Result<()> {
        let storage = migrated_storage().await?;
        let settings = storage
            .save_app_settings_patch(&AppSettingsPatch {
                library_root: Some("/library".to_owned()),
                download_root: Some("/downloads".to_owned()),
                ..Default::default()
            })
            .await?;

        assert_eq!(storage.app_settings().await?, settings);

        Ok(())
    }

    #[tokio::test]
    async fn clears_missing_app_settings() -> Result<()> {
        let storage = migrated_storage().await?;

        storage
            .save_app_settings_patch(&AppSettingsPatch {
                library_root: Some("/library".to_owned()),
                download_root: Some("/downloads".to_owned()),
                ..Default::default()
            })
            .await?;
        storage
            .save_app_settings_patch(&AppSettingsPatch {
                library_root: Some("/library".to_owned()),
                download_root: None,
                ..Default::default()
            })
            .await?;

        assert_eq!(
            storage.app_settings().await?,
            AppSettings {
                library_root: Some("/library".to_owned()),
                download_root: None,
                ..Default::default()
            }
        );

        Ok(())
    }

    #[tokio::test]
    async fn creates_updates_and_disables_accounts() -> Result<()> {
        let storage = migrated_storage().await?;

        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .record_account_login("account-a", "2026-05-09T00:02:00.000Z")
            .await?;
        storage
            .save_account(&AccountUpsert {
                id: "account-a".to_owned(),
                label: "Renamed".to_owned(),
                customer_id: "customer-account-a".to_owned(),
                enabled: true,
            })
            .await?;
        storage.set_account_enabled("account-a", false).await?;

        let accounts = storage.accounts().await?;

        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].id, "account-a");
        assert_eq!(accounts[0].label, "Renamed");
        assert_eq!(accounts[0].customer_id, "customer-account-a");
        assert!(!accounts[0].enabled);
        assert_eq!(
            accounts[0].last_login_at,
            Some("2026-05-09T00:02:00.000Z".to_owned())
        );

        Ok(())
    }

    #[tokio::test]
    async fn deletes_account_source_without_deleting_global_work_cache() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .save_account(&account("account-b", "Account B"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work(
                        "RJ000001",
                        "Shared Work",
                        "Maker One",
                        "2026-01-01T00:00:00Z",
                    ),
                    work(
                        "RJ000002",
                        "Downloaded Local Work",
                        "Maker Two",
                        "2026-01-02T00:00:00Z",
                    ),
                    work(
                        "RJ000003",
                        "Hidden After Removal",
                        "Maker Three",
                        "2026-01-03T00:00:00Z",
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                    account_work("RJ000003", "2026-02-03T00:00:00Z"),
                ],
            ))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-b",
                "sync-b-1",
                vec![work(
                    "RJ000001",
                    "Shared Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-03-01T00:00:00Z")],
            ))
            .await?;
        storage
            .save_work_download(&WorkDownloadUpdate {
                work_id: "RJ000002".to_owned(),
                status: WorkDownloadStatus::Downloaded,
                local_path: Some("/library/RJ000002".to_owned()),
                staging_path: None,
                unpack_policy: "manual".to_owned(),
                bytes_received: 0,
                bytes_total: None,
                error_code: None,
                error_message: None,
                started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                completed_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                updated_at: "2026-05-11T00:00:00.000Z".to_owned(),
            })
            .await?;

        storage.delete_account("account-a").await?;

        let accounts = storage.accounts().await?;
        let page = storage
            .list_products(&ProductListQuery {
                sort: ProductSort::TitleAsc,
                ..ProductListQuery::default()
            })
            .await?;
        let work_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM works")
            .fetch_one(&storage.pool)
            .await?;
        let removed_owner_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM account_works WHERE account_id = 'account-a'")
                .fetch_one(&storage.pool)
                .await?;
        let removed_sync_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM sync_runs WHERE account_id = 'account-a'")
                .fetch_one(&storage.pool)
                .await?;

        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].id, "account-b");
        assert_eq!(page.total_count, 2);
        assert_eq!(page.products[0].work_id, "RJ000002");
        assert_eq!(page.products[0].owners[0].label, LOCAL_PRODUCT_OWNER_LABEL);
        assert_eq!(page.products[1].work_id, "RJ000001");
        assert_eq!(page.products[1].owners[0].account_id, "account-b");
        assert_eq!(work_count, 3);
        assert_eq!(removed_owner_count, 0);
        assert_eq!(removed_sync_count, 0);

        Ok(())
    }

    #[tokio::test]
    async fn missing_account_updates_return_not_found() -> Result<()> {
        let storage = migrated_storage().await?;

        assert!(matches!(
            storage.set_account_enabled("missing", true).await,
            Err(StorageError::NotFound {
                entity: "account",
                id
            }) if id == "missing"
        ));
        assert!(matches!(
            storage.delete_account("missing").await,
            Err(StorageError::NotFound {
                entity: "account",
                id
            }) if id == "missing"
        ));

        Ok(())
    }

    #[tokio::test]
    async fn unified_product_list_collapses_duplicate_ownership() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .save_account(&account("account-b", "Account B"))
            .await?;

        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work(
                        "RJ000001",
                        "Shared Work",
                        "Maker One",
                        "2026-01-01T00:00:00Z",
                    ),
                    work(
                        "RJ000002",
                        "Account A Work",
                        "Maker Two",
                        "2026-01-02T00:00:00Z",
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-b",
                "sync-b-1",
                vec![work(
                    "RJ000001",
                    "Shared Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-03-01T00:00:00Z")],
            ))
            .await?;

        let page = storage
            .list_products(&ProductListQuery {
                sort: ProductSort::TitleAsc,
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(page.total_count, 2);
        assert_eq!(page.products.len(), 2);
        assert_eq!(page.products[1].work_id, "RJ000001");
        assert_eq!(page.products[1].owners.len(), 2);
        assert_eq!(page.products[1].owners[0].account_id, "account-a");
        assert_eq!(page.products[1].owners[1].account_id, "account-b");
        assert_eq!(
            page.products[1].earliest_purchased_at,
            Some("2026-02-01T00:00:00Z".to_owned())
        );
        assert_eq!(
            page.products[1].latest_purchased_at,
            Some("2026-03-01T00:00:00Z".to_owned())
        );

        let filtered_page = storage
            .list_products(&ProductListQuery {
                account_id: Some("account-b".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(filtered_page.total_count, 1);
        assert_eq!(filtered_page.products[0].work_id, "RJ000001");
        assert_eq!(filtered_page.products[0].owners.len(), 2);

        Ok(())
    }

    #[tokio::test]
    async fn disabled_accounts_are_excluded_from_default_product_list() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .save_account(&account("account-b", "Account B"))
            .await?;

        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work(
                        "RJ000001",
                        "Shared Work",
                        "Maker One",
                        "2026-01-01T00:00:00Z",
                    ),
                    work("RJ000002", "Only A", "Maker Two", "2026-01-02T00:00:00Z"),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-b",
                "sync-b-1",
                vec![work(
                    "RJ000001",
                    "Shared Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-03-01T00:00:00Z")],
            ))
            .await?;

        storage.set_account_enabled("account-a", false).await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(page.products[0].work_id, "RJ000001");
        assert_eq!(page.products[0].owners.len(), 1);
        assert_eq!(page.products[0].owners[0].account_id, "account-b");

        Ok(())
    }

    #[tokio::test]
    async fn product_list_hides_missing_detail_placeholders_without_deleting_cache() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work(
                        "RJ000001",
                        "Visible Work",
                        "Maker One",
                        "2026-01-01T00:00:00Z",
                    ),
                    work_with_raw_json(
                        "RJ000002",
                        "RJ000002",
                        "",
                        "2026-01-02T00:00:00Z",
                        r#"{
                            "workno": "RJ000002",
                            "source": "content/sales",
                            "detail_status": "missing_from_content_works",
                            "sales_date": "2026-01-02T00:00:00Z"
                        }"#,
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;
        let search_page = storage
            .list_products(&ProductListQuery {
                search: Some("RJ000002".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;
        let cached_placeholder_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM works WHERE work_id = 'RJ000002'")
                .fetch_one(&storage.pool)
                .await?;
        let current_ownership_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM account_works WHERE work_id = 'RJ000002' AND is_current = 1",
        )
        .fetch_one(&storage.pool)
        .await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(page.products.len(), 1);
        assert_eq!(page.products[0].work_id, "RJ000001");
        assert_eq!(search_page.total_count, 0);
        assert_eq!(search_page.products.len(), 0);
        assert_eq!(cached_placeholder_count, 1);
        assert_eq!(current_ownership_count, 1);

        Ok(())
    }

    #[tokio::test]
    async fn product_list_groups_source_credits_from_raw_json() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work_with_raw_json(
                    "RJ000001",
                    "Credit Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                    r#"{
                        "workno": "RJ000001",
                        "tags": [
                            { "class": "genre", "name": "ASMR" },
                            { "class": "voice_by", "name": "Voice One" },
                            { "class": "voice_by", "name": "Voice One" },
                            { "class": "voice_by", "name": "Voice Two" },
                            { "class": "illust_by", "name": "Illust One" },
                            { "class": "scenario_by", "name": "Scenario One" },
                            { "class": "created_by", "name": "Creator One" },
                            { "class": "music_by", "name": "Music One" },
                            { "class": "other_by", "name": "Other One" },
                            { "class": "unknown_by", "name": "Unknown Credit" }
                        ]
                    }"#,
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(page.products[0].credit_groups.len(), 6);
        assert_eq!(page.products[0].credit_groups[0].kind, "voice");
        assert_eq!(page.products[0].credit_groups[0].label, "CV");
        assert_eq!(
            page.products[0].credit_groups[0].names,
            vec!["Voice One".to_owned(), "Voice Two".to_owned()]
        );
        assert_eq!(page.products[0].credit_groups[1].kind, "illust");
        assert_eq!(page.products[0].credit_groups[2].kind, "scenario");
        assert_eq!(page.products[0].credit_groups[3].kind, "creator");
        assert_eq!(page.products[0].credit_groups[4].kind, "music");
        assert_eq!(page.products[0].credit_groups[5].kind, "other");
        assert_eq!(
            page.products[0].credit_groups[5].names,
            vec!["Other One".to_owned(), "Unknown Credit".to_owned()]
        );

        Ok(())
    }

    #[tokio::test]
    async fn product_list_includes_content_size_from_raw_json() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work_with_raw_json(
                    "RJ000001",
                    "Sized Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                    r#"{"workno":"RJ000001","content_size":123456}"#,
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(page.products[0].content_size_bytes, Some(123456));

        Ok(())
    }

    #[tokio::test]
    async fn product_detail_assembles_cached_metadata_without_new_storage() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![CachedWork {
                    title_json: r#"{"en_US":"Detail Work","ja_JP":"詳細作品"}"#.to_owned(),
                    maker_json: Some(r#"{"ja_JP":"Maker JP","en_US":"Maker EN"}"#.to_owned()),
                    raw_json: r#"{
                        "workno": "RJ000001",
                        "content_size": "2048",
                        "tags": [
                            { "class": "genre", "name": "ASMR" },
                            { "class": "voice_by", "name": "Voice One" },
                            { "class": "genre", "name": "ASMR" }
                        ],
                        "viewer_type": "download"
                    }"#
                    .to_owned(),
                    ..work(
                        "RJ000001",
                        "Detail Work",
                        "Maker JP",
                        "2026-01-01T00:00:00Z",
                    )
                }],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        storage
            .save_work_download(&WorkDownloadUpdate {
                work_id: "RJ000001".to_owned(),
                status: WorkDownloadStatus::Downloaded,
                local_path: Some("/library/RJ000001".to_owned()),
                staging_path: None,
                unpack_policy: "unpack_when_recognized".to_owned(),
                bytes_received: 2048,
                bytes_total: Some(2048),
                error_code: None,
                error_message: None,
                started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                completed_at: Some("2026-05-11T00:01:00.000Z".to_owned()),
                updated_at: "2026-05-11T00:01:00.000Z".to_owned(),
            })
            .await?;

        let detail = storage
            .product_detail("RJ000001", &LanguagePriority::default())
            .await?;

        assert_eq!(detail.work_id, "RJ000001");
        assert_eq!(detail.content_size_bytes, Some(2048));
        assert_eq!(detail.title_variants.len(), 2);
        assert_eq!(detail.maker_names.len(), 2);
        assert_eq!(detail.credit_groups[0].names, vec!["Voice One".to_owned()]);
        assert_eq!(detail.tags.len(), 2);
        assert_eq!(detail.tags[0].class, "genre");
        assert_eq!(detail.download.status, WorkDownloadStatus::Downloaded);
        assert_eq!(detail.owners[0].label, "Account A");

        Ok(())
    }

    #[tokio::test]
    async fn complete_sync_marks_missing_ownership_stale_without_deleting_history() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work("RJ000001", "Old Work", "Maker One", "2026-01-01T00:00:00Z"),
                    work("RJ000002", "Kept Work", "Maker Two", "2026-01-02T00:00:00Z"),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-2",
                vec![work(
                    "RJ000002",
                    "Kept Work",
                    "Maker Two",
                    "2026-01-02T00:00:00Z",
                )],
                vec![account_work("RJ000002", "2026-02-02T00:00:00Z")],
            ))
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;
        let stale_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM account_works WHERE is_current = 0")
                .fetch_one(&storage.pool)
                .await?;
        let sync_runs = storage.sync_runs_for_account("account-a").await?;
        let accounts = storage.accounts().await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(page.products[0].work_id, "RJ000002");
        assert_eq!(stale_count, 1);
        assert_eq!(sync_runs.len(), 2);
        assert_eq!(sync_runs[0].status, SyncRunStatus::Completed);
        assert_eq!(
            accounts[0].last_sync_at,
            Some("2026-05-09T00:01:00.000Z".to_owned())
        );

        Ok(())
    }

    #[tokio::test]
    async fn sync_failure_is_recorded_without_marking_existing_cache_stale() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Existing Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        storage
            .record_sync_failure(&SyncFailure {
                sync_run_id: "sync-a-failed".to_owned(),
                account_id: "account-a".to_owned(),
                started_at: "2026-05-09T00:02:00.000Z".to_owned(),
                completed_at: "2026-05-09T00:03:00.000Z".to_owned(),
                error_code: Some("network".to_owned()),
                error_message: Some("network unavailable".to_owned()),
            })
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;
        let sync_runs = storage.sync_runs_for_account("account-a").await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(sync_runs.len(), 2);
        assert_eq!(sync_runs[0].status, SyncRunStatus::Failed);
        assert_eq!(sync_runs[0].error_code, Some("network".to_owned()));

        Ok(())
    }

    #[tokio::test]
    async fn sync_cancellation_is_recorded_with_cancelled_status() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        storage
            .record_sync_cancellation(&SyncCancellation {
                sync_run_id: "sync-a-cancelled".to_owned(),
                account_id: "account-a".to_owned(),
                started_at: "2026-05-09T00:02:00.000Z".to_owned(),
                completed_at: "2026-05-09T00:03:00.000Z".to_owned(),
            })
            .await?;

        let sync_runs = storage.sync_runs_for_account("account-a").await?;

        assert_eq!(sync_runs.len(), 1);
        assert_eq!(sync_runs[0].status, SyncRunStatus::Cancelled);
        assert_eq!(sync_runs[0].error_code, Some("cancelled".to_owned()));

        Ok(())
    }

    #[tokio::test]
    async fn failed_sync_commit_rolls_back_partial_writes() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        let result = storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                Vec::new(),
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await;

        assert!(result.is_err());
        assert_eq!(
            storage.sync_runs_for_account("account-a").await?,
            Vec::new()
        );
        assert_eq!(
            storage
                .list_products(&ProductListQuery::default())
                .await?
                .total_count,
            0
        );

        Ok(())
    }

    #[tokio::test]
    async fn explicit_write_transaction_can_roll_back_library_changes() -> Result<()> {
        let storage = migrated_storage().await?;
        let mut transaction = storage.begin_write().await?;

        transaction
            .upsert_account(&account("account-a", "Account A"))
            .await?;
        transaction
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Rolled Back Work",
                    "Maker One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        transaction.rollback().await?;

        assert_eq!(storage.accounts().await?, Vec::new());
        assert_eq!(
            storage
                .list_products(&ProductListQuery::default())
                .await?
                .total_count,
            0
        );

        Ok(())
    }

    #[tokio::test]
    async fn product_list_search_and_sort_use_localized_names() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work("RJ000001", "Alpha", "Circle One", "2026-01-01T00:00:00Z"),
                    work("RJ000002", "Beta", "Special Maker", "2026-03-01T00:00:00Z"),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;

        let search_page = storage
            .list_products(&ProductListQuery {
                search: Some("Special".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;
        let sorted_page = storage
            .list_products(&ProductListQuery {
                sort: ProductSort::PublishedAtDesc,
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(search_page.total_count, 1);
        assert_eq!(search_page.products[0].work_id, "RJ000002");
        assert_eq!(sorted_page.products[0].work_id, "RJ000002");

        Ok(())
    }

    #[tokio::test]
    async fn product_list_searches_cached_tag_names() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work_with_raw_json(
                    "RJ000001",
                    "Tagged Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                    r#"{
                        "workno": "RJ000001",
                        "tags": [
                            { "class": "genre", "name": "Deep Sleep" },
                            { "class": "voice_by", "name": "Voice Person" }
                        ]
                    }"#,
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;

        let genre_page = storage
            .list_products(&ProductListQuery {
                search: Some("Deep Sleep".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;
        let credit_page = storage
            .list_products(&ProductListQuery {
                search: Some("Voice Person".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(genre_page.total_count, 1);
        assert_eq!(genre_page.products[0].work_id, "RJ000001");
        assert_eq!(credit_page.total_count, 1);
        assert_eq!(credit_page.products[0].work_id, "RJ000001");

        Ok(())
    }

    #[tokio::test]
    async fn product_custom_tags_are_searchable_filterable_and_excludable() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work(
                        "RJ000001",
                        "First Work",
                        "Circle One",
                        "2026-01-01T00:00:00Z",
                    ),
                    work(
                        "RJ000002",
                        "Second Work",
                        "Circle Two",
                        "2026-01-02T00:00:00Z",
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                ],
            ))
            .await?;

        let first_tags = storage
            .set_work_custom_tags(
                "RJ000001",
                &[
                    " Favorite ".to_owned(),
                    "Sleep   Aid".to_owned(),
                    "favorite".to_owned(),
                    "".to_owned(),
                ],
            )
            .await?;
        storage
            .set_work_custom_tags("RJ000002", &["Queued".to_owned()])
            .await?;

        let search_page = storage
            .list_products(&ProductListQuery {
                search: Some("sleep aid".to_owned()),
                sort: ProductSort::TitleAsc,
                ..ProductListQuery::default()
            })
            .await?;
        let include_page = storage
            .list_products(&ProductListQuery {
                custom_tag_names: vec!["favorite".to_owned()],
                sort: ProductSort::TitleAsc,
                ..ProductListQuery::default()
            })
            .await?;
        let excluded_page = storage
            .list_products(&ProductListQuery {
                excluded_custom_tag_names: vec!["Favorite".to_owned()],
                sort: ProductSort::TitleAsc,
                ..ProductListQuery::default()
            })
            .await?;
        let facets = storage
            .product_filter_facets(&ProductListQuery::default())
            .await?;
        let detail = storage
            .product_detail("RJ000001", &LanguagePriority::default())
            .await?;

        assert_eq!(
            first_tags,
            vec![
                ProductCustomTag {
                    name: "Favorite".to_owned()
                },
                ProductCustomTag {
                    name: "Sleep Aid".to_owned()
                }
            ]
        );
        assert_eq!(search_page.total_count, 1);
        assert_eq!(search_page.products[0].work_id, "RJ000001");
        assert_eq!(include_page.total_count, 1);
        assert_eq!(include_page.products[0].work_id, "RJ000001");
        assert_eq!(excluded_page.total_count, 1);
        assert_eq!(excluded_page.products[0].work_id, "RJ000002");
        assert_eq!(
            detail.custom_tags,
            vec![
                ProductCustomTag {
                    name: "Favorite".to_owned()
                },
                ProductCustomTag {
                    name: "Sleep Aid".to_owned()
                }
            ]
        );
        assert_eq!(
            facets
                .custom_tags
                .iter()
                .map(|tag| (tag.name.as_str(), tag.count))
                .collect::<Vec<_>>(),
            [("Favorite", 1), ("Queued", 1), ("Sleep Aid", 1)]
        );

        Ok(())
    }

    #[tokio::test]
    async fn product_filter_facets_return_all_matching_makers() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;

        let works = (0..30)
            .map(|index| {
                work(
                    &format!("RJ{index:06}"),
                    &format!("Work {index:02}"),
                    &format!("Maker {index:02}"),
                    "2026-01-01T00:00:00Z",
                )
            })
            .collect::<Vec<_>>();
        let account_works = works
            .iter()
            .map(|work| account_work(&work.work_id, "2026-02-01T00:00:00Z"))
            .collect::<Vec<_>>();

        storage
            .commit_account_sync(&sync_commit("account-a", "sync-a-1", works, account_works))
            .await?;

        let facets = storage
            .product_filter_facets(&ProductListQuery {
                maker_keys: vec!["id:maker-Maker 00".to_owned()],
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(facets.makers.len(), 30);
        assert_eq!(facets.makers[0].name, "Maker 00");
        assert_eq!(facets.makers[29].name, "Maker 29");
        assert!(facets.makers.iter().all(|maker| maker.count == 1));

        Ok(())
    }

    #[tokio::test]
    async fn product_list_can_filter_by_age_category() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work_with_age(
                        "RJ000001",
                        "All Ages",
                        "Circle One",
                        "2026-01-01T00:00:00Z",
                        "all",
                    ),
                    work_with_age(
                        "RJ000002",
                        "Fifteen",
                        "Circle Two",
                        "2026-01-02T00:00:00Z",
                        "r15",
                    ),
                    work_with_age(
                        "RJ000003",
                        "Eighteen",
                        "Circle Three",
                        "2026-01-03T00:00:00Z",
                        "r18",
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                    account_work("RJ000003", "2026-02-03T00:00:00Z"),
                ],
            ))
            .await?;

        let all_ages_page = storage
            .list_products(&ProductListQuery {
                age_category: Some(ProductAgeCategory::All),
                ..ProductListQuery::default()
            })
            .await?;
        let r15_page = storage
            .list_products(&ProductListQuery {
                age_category: Some(ProductAgeCategory::R15),
                ..ProductListQuery::default()
            })
            .await?;
        let r18_page = storage
            .list_products(&ProductListQuery {
                age_category: Some(ProductAgeCategory::R18),
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(all_ages_page.total_count, 1);
        assert_eq!(all_ages_page.products[0].work_id, "RJ000001");
        assert_eq!(r15_page.total_count, 1);
        assert_eq!(r15_page.products[0].work_id, "RJ000002");
        assert_eq!(r18_page.total_count, 1);
        assert_eq!(r18_page.products[0].work_id, "RJ000003");

        Ok(())
    }

    #[tokio::test]
    async fn product_list_can_filter_by_type_group() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![
                    work_with_type(
                        "RJ000001",
                        "Voice Work",
                        "Circle One",
                        "2026-01-01T00:00:00Z",
                        "SOU",
                    ),
                    work_with_type(
                        "RJ000002",
                        "Video Work",
                        "Circle Two",
                        "2026-01-02T00:00:00Z",
                        "MOV",
                    ),
                    work_with_type(
                        "RJ000003",
                        "Game Work",
                        "Circle Three",
                        "2026-01-03T00:00:00Z",
                        "SLN",
                    ),
                    work_with_type(
                        "RJ000004",
                        "Comic Work",
                        "Circle Four",
                        "2026-01-04T00:00:00Z",
                        "COM",
                    ),
                    work_with_type(
                        "RJ000005",
                        "Other Work",
                        "Circle Five",
                        "2026-01-05T00:00:00Z",
                        "SOF",
                    ),
                    work_with_type(
                        "RJ000006",
                        "Voice Comic Work",
                        "Circle Six",
                        "2026-01-06T00:00:00Z",
                        "VCM",
                    ),
                ],
                vec![
                    account_work("RJ000001", "2026-02-01T00:00:00Z"),
                    account_work("RJ000002", "2026-02-02T00:00:00Z"),
                    account_work("RJ000003", "2026-02-03T00:00:00Z"),
                    account_work("RJ000004", "2026-02-04T00:00:00Z"),
                    account_work("RJ000005", "2026-02-05T00:00:00Z"),
                    account_work("RJ000006", "2026-02-06T00:00:00Z"),
                ],
            ))
            .await?;

        let audio_page = storage
            .list_products(&ProductListQuery {
                type_group: Some(ProductTypeGroup::Audio),
                ..ProductListQuery::default()
            })
            .await?;
        let video_page = storage
            .list_products(&ProductListQuery {
                type_group: Some(ProductTypeGroup::Video),
                ..ProductListQuery::default()
            })
            .await?;
        let game_page = storage
            .list_products(&ProductListQuery {
                type_group: Some(ProductTypeGroup::Game),
                ..ProductListQuery::default()
            })
            .await?;
        let image_page = storage
            .list_products(&ProductListQuery {
                type_group: Some(ProductTypeGroup::Image),
                ..ProductListQuery::default()
            })
            .await?;
        let other_page = storage
            .list_products(&ProductListQuery {
                type_group: Some(ProductTypeGroup::Other),
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(audio_page.products[0].work_id, "RJ000001");
        assert_eq!(video_page.products[0].work_id, "RJ000002");
        assert_eq!(game_page.products[0].work_id, "RJ000003");
        assert_eq!(
            image_page
                .products
                .iter()
                .map(|product| product.work_id.as_str())
                .collect::<Vec<_>>(),
            ["RJ000006", "RJ000004"]
        );
        assert_eq!(other_page.products[0].work_id, "RJ000005");

        Ok(())
    }

    #[tokio::test]
    async fn product_list_includes_download_state() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Downloaded Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;

        let initial_page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(
            initial_page.products[0].download.status,
            WorkDownloadStatus::NotDownloaded
        );

        storage
            .save_work_download(&WorkDownloadUpdate {
                work_id: "RJ000001".to_owned(),
                status: WorkDownloadStatus::Downloaded,
                local_path: Some("/library/RJ000001".to_owned()),
                staging_path: Some("/downloads/RJ000001".to_owned()),
                unpack_policy: "unpack_when_recognized".to_owned(),
                bytes_received: 42,
                bytes_total: Some(42),
                error_code: None,
                error_message: None,
                started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                completed_at: Some("2026-05-11T00:01:00.000Z".to_owned()),
                updated_at: "2026-05-11T00:01:00.000Z".to_owned(),
            })
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;
        let state = &page.products[0].download;

        assert_eq!(state.status, WorkDownloadStatus::Downloaded);
        assert_eq!(state.local_path, Some("/library/RJ000001".to_owned()));
        assert_eq!(state.bytes_received, 42);
        assert_eq!(state.bytes_total, Some(42));

        storage.delete_work_download("RJ000001").await?;
        let removed_page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(
            removed_page.products[0].download.status,
            WorkDownloadStatus::NotDownloaded
        );
        assert_eq!(removed_page.products[0].download.local_path, None);

        Ok(())
    }

    #[tokio::test]
    async fn product_list_includes_local_only_download_imports() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .import_local_work_downloads(&[LocalWorkDownloadImport {
                work: CachedWork {
                    work_id: "RJ123456".to_owned(),
                    title_json: r#"{"en_US":"[RJ123456] Local Folder"}"#.to_owned(),
                    maker_id: None,
                    maker_json: None,
                    work_type: None,
                    age_category: None,
                    thumbnail_url: None,
                    registered_at: None,
                    published_at: None,
                    updated_at: None,
                    raw_json: r#"{"workno":"RJ123456","source":"local_scan","detail_status":"local_only"}"#
                        .to_owned(),
                    last_detail_sync_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
                download: WorkDownloadUpdate {
                    work_id: "RJ123456".to_owned(),
                    status: WorkDownloadStatus::Downloaded,
                    local_path: Some("/library/[RJ123456] Local Folder".to_owned()),
                    staging_path: None,
                    unpack_policy: "manual".to_owned(),
                    bytes_received: 0,
                    bytes_total: None,
                    error_code: None,
                    error_message: None,
                    started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    completed_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    updated_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
            }])
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;
        let account_page = storage
            .list_products(&ProductListQuery {
                account_id: Some("account-a".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(page.products[0].work_id, "RJ123456");
        assert_eq!(page.products[0].title, "[RJ123456] Local Folder");
        assert_eq!(page.products[0].owners.len(), 1);
        assert_eq!(
            page.products[0].owners[0].account_id,
            LOCAL_PRODUCT_OWNER_ID
        );
        assert_eq!(page.products[0].owners[0].label, LOCAL_PRODUCT_OWNER_LABEL);
        assert_eq!(
            page.products[0].download.status,
            WorkDownloadStatus::Downloaded
        );
        assert_eq!(account_page.total_count, 0);
        assert_eq!(account_page.products.len(), 0);

        Ok(())
    }

    #[tokio::test]
    async fn local_download_import_can_hydrate_placeholder_metadata() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .import_local_work_downloads(&[LocalWorkDownloadImport {
                work: CachedWork {
                    work_id: "RJ123456".to_owned(),
                    title_json: r#"{"en_US":"RJ123456"}"#.to_owned(),
                    maker_id: None,
                    maker_json: None,
                    work_type: None,
                    age_category: None,
                    thumbnail_url: None,
                    registered_at: None,
                    published_at: None,
                    updated_at: None,
                    raw_json: r#"{"workno":"RJ123456","source":"local_scan","detail_status":"local_only"}"#
                        .to_owned(),
                    last_detail_sync_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
                download: WorkDownloadUpdate {
                    work_id: "RJ123456".to_owned(),
                    status: WorkDownloadStatus::Downloaded,
                    local_path: Some("/library/RJ123456".to_owned()),
                    staging_path: None,
                    unpack_policy: "manual".to_owned(),
                    bytes_received: 0,
                    bytes_total: None,
                    error_code: None,
                    error_message: None,
                    started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    completed_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    updated_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
            }])
            .await?;

        assert!(
            storage
                .work_needs_local_metadata_hydration("RJ123456")
                .await?
        );

        storage
            .import_local_work_downloads_with_metadata(
                &[],
                &[CachedWork {
                    raw_json: r#"{"workno":"RJ123456","source":"public_product","contents_file_size":2048}"#
                        .to_owned(),
                    ..work("RJ123456", "Hydrated Work", "Public Maker", "2026-01-01T00:00:00Z")
                }],
            )
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(page.products[0].title, "Hydrated Work");
        assert_eq!(page.products[0].maker_name.as_deref(), Some("Public Maker"));
        assert_eq!(page.products[0].content_size_bytes, Some(2048));
        assert!(
            !storage
                .work_needs_local_metadata_hydration("RJ123456")
                .await?
        );

        Ok(())
    }

    #[tokio::test]
    async fn product_list_filters_and_searches_local_only_source() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Owned Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        storage
            .import_local_work_downloads(&[LocalWorkDownloadImport {
                work: CachedWork {
                    work_id: "RJ123456".to_owned(),
                    title_json: r#"{"en_US":"[RJ123456] Local Folder"}"#.to_owned(),
                    maker_id: None,
                    maker_json: None,
                    work_type: None,
                    age_category: None,
                    thumbnail_url: None,
                    registered_at: None,
                    published_at: None,
                    updated_at: None,
                    raw_json: r#"{"workno":"RJ123456","source":"local_scan","detail_status":"local_only"}"#
                        .to_owned(),
                    last_detail_sync_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
                download: WorkDownloadUpdate {
                    work_id: "RJ123456".to_owned(),
                    status: WorkDownloadStatus::Downloaded,
                    local_path: Some("/library/[RJ123456] Local Folder".to_owned()),
                    staging_path: None,
                    unpack_policy: "manual".to_owned(),
                    bytes_received: 0,
                    bytes_total: None,
                    error_code: None,
                    error_message: None,
                    started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    completed_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                    updated_at: "2026-05-11T00:00:00.000Z".to_owned(),
                },
            }])
            .await?;

        let local_page = storage
            .list_products(&ProductListQuery {
                source_groups: vec![ProductSourceGroup::LocalOnly],
                ..ProductListQuery::default()
            })
            .await?;
        let owned_page = storage
            .list_products(&ProductListQuery {
                source_groups: vec![ProductSourceGroup::Owned],
                ..ProductListQuery::default()
            })
            .await?;
        let searched_page = storage
            .list_products(&ProductListQuery {
                search: Some("not owned".to_owned()),
                ..ProductListQuery::default()
            })
            .await?;
        let account_local_page = storage
            .list_products(&ProductListQuery {
                account_id: Some("account-a".to_owned()),
                source_groups: vec![ProductSourceGroup::LocalOnly],
                ..ProductListQuery::default()
            })
            .await?;

        assert_eq!(local_page.total_count, 1);
        assert_eq!(local_page.products[0].work_id, "RJ123456");
        assert_eq!(
            local_page.products[0].owners[0].account_id,
            LOCAL_PRODUCT_OWNER_ID
        );
        assert_eq!(owned_page.total_count, 1);
        assert_eq!(owned_page.products[0].work_id, "RJ000001");
        assert_eq!(searched_page.total_count, 1);
        assert_eq!(searched_page.products[0].work_id, "RJ123456");
        assert_eq!(account_local_page.total_count, 0);

        Ok(())
    }

    #[tokio::test]
    async fn local_download_import_preserves_existing_work_and_download_state() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Synced Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        storage
            .save_work_download(&WorkDownloadUpdate {
                work_id: "RJ000001".to_owned(),
                status: WorkDownloadStatus::Downloaded,
                local_path: Some("/library/RJ000001".to_owned()),
                staging_path: None,
                unpack_policy: "unpack_when_recognized".to_owned(),
                bytes_received: 42,
                bytes_total: Some(42),
                error_code: None,
                error_message: None,
                started_at: Some("2026-05-11T00:00:00.000Z".to_owned()),
                completed_at: Some("2026-05-11T00:01:00.000Z".to_owned()),
                updated_at: "2026-05-11T00:01:00.000Z".to_owned(),
            })
            .await?;

        storage
            .import_local_work_downloads(&[LocalWorkDownloadImport {
                work: CachedWork {
                    work_id: "RJ000001".to_owned(),
                    title_json: r#"{"en_US":"[RJ000001] Local Folder"}"#.to_owned(),
                    maker_id: None,
                    maker_json: None,
                    work_type: None,
                    age_category: None,
                    thumbnail_url: None,
                    registered_at: None,
                    published_at: None,
                    updated_at: None,
                    raw_json: r#"{"workno":"RJ000001","source":"local_scan","detail_status":"local_only"}"#
                        .to_owned(),
                    last_detail_sync_at: "2026-05-11T00:02:00.000Z".to_owned(),
                },
                download: WorkDownloadUpdate {
                    work_id: "RJ000001".to_owned(),
                    status: WorkDownloadStatus::Downloaded,
                    local_path: Some("/library/[RJ000001] Local Folder".to_owned()),
                    staging_path: None,
                    unpack_policy: "manual".to_owned(),
                    bytes_received: 0,
                    bytes_total: None,
                    error_code: None,
                    error_message: None,
                    started_at: Some("2026-05-11T00:02:00.000Z".to_owned()),
                    completed_at: Some("2026-05-11T00:02:00.000Z".to_owned()),
                    updated_at: "2026-05-11T00:02:00.000Z".to_owned(),
                },
            }])
            .await?;

        let page = storage.list_products(&ProductListQuery::default()).await?;

        assert_eq!(page.total_count, 1);
        assert_eq!(page.products[0].title, "Synced Work");
        assert_eq!(page.products[0].owners[0].label, "Account A");
        assert_eq!(
            page.products[0].download.local_path,
            Some("/library/RJ000001".to_owned())
        );
        assert_eq!(page.products[0].download.bytes_received, 42);
        assert_eq!(
            page.products[0].download.unpack_policy,
            Some("unpack_when_recognized".to_owned())
        );

        Ok(())
    }

    #[tokio::test]
    async fn download_account_for_work_uses_enabled_current_owner() -> Result<()> {
        let storage = migrated_storage().await?;
        storage
            .save_account(&account("account-a", "Account A"))
            .await?;
        storage
            .save_account(&account("account-b", "Account B"))
            .await?;
        storage.set_account_enabled("account-a", false).await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-a",
                "sync-a-1",
                vec![work(
                    "RJ000001",
                    "Owned Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-01T00:00:00Z")],
            ))
            .await?;
        storage
            .commit_account_sync(&sync_commit(
                "account-b",
                "sync-b-1",
                vec![work(
                    "RJ000001",
                    "Owned Work",
                    "Circle One",
                    "2026-01-01T00:00:00Z",
                )],
                vec![account_work("RJ000001", "2026-02-02T00:00:00Z")],
            ))
            .await?;

        let account = storage.download_account_for_work("RJ000001", None).await?;

        assert_eq!(account.id, "account-b");
        assert!(matches!(
            storage
                .download_account_for_work("RJ000001", Some("account-a"))
                .await,
            Err(StorageError::NotFound { .. })
        ));

        Ok(())
    }
}

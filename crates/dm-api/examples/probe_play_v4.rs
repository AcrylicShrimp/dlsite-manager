//! Read-only contract check. No library writes, downloads, redirects or raw responses.
#[path = "../../test_support/session.rs"]
mod session;
use dm_api::{ContentCount, DlsiteClient, Purchase, Work, WorkId};
use reqwest::{redirect::Policy, Client, RequestBuilder};
use reqwest_cookie_store::CookieStoreMutex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::Duration,
};

const PLAY: &str = "https://play.dlsite.com/api";
type Check<T> = Result<T, &'static str>;

async fn read(stage: &str, request: RequestBuilder) -> Check<Value> {
    let response = request.send().await.map_err(|_| "HTTP transport")?;
    println!("{stage} HTTP {}", response.status().as_u16());
    if !response.status().is_success() {
        return Err("unexpected HTTP status");
    }
    response.json().await.map_err(|_| "non-JSON response")
}

// Reuse the current model as a parity check, without changing production decoding.
fn project(row: &Value) -> Check<Work> {
    let maker = row
        .get("original_maker")
        .filter(|m| !m.is_null())
        .unwrap_or(&row["maker"]);
    let tags = row["tags"]
        .as_array()
        .ok_or("tags")?
        .iter()
        .map(|t| json!({"class":t["classification"],"name":t["name"]}))
        .collect::<Vec<_>>();
    serde_json::from_value(json!({
        "workno":row["workno"],"name":row["name"],"maker":maker,"work_type":row["work_type"],
        "age_category":row["age"],"genre_ids":row["genre_ids"],
        "work_files":{"main":row["images"]["main"],"sam":row["images"]["thumb"]},
        "regist_date":row["release_date"],"sales_date":row["release_date"],
        "upgrade_date":row["last_release_date"],"content_size":row["pc_file_size"],"tags":tags
    }))
    .map_err(|_| "v4 projection incompatible with current Work")
}

fn sample(rows: &[Purchase], limit: usize) -> Vec<WorkId> {
    let mut seen = BTreeSet::new();
    let unique: Vec<_> = rows.iter().filter(|p| seen.insert(&p.id)).collect();
    let count = limit.min(unique.len());
    (0..count)
        .map(|i| unique[i * unique.len() / count].id.clone())
        .collect()
}

fn sales(rows: &[Purchase]) -> Vec<(&str, chrono::DateTime<chrono::Utc>)> {
    let mut pairs: Vec<_> = rows
        .iter()
        .map(|p| (p.id.as_ref(), p.purchased_at))
        .collect();
    pairs.sort_unstable();
    pairs
}

#[tokio::main]
async fn main() -> Check<()> {
    let client = DlsiteClient::new(Default::default()).map_err(|_| "API client")?;
    session::restore(&client).map_err(|_| "check DMSITE_TEST_VAULT and DMSITE_TEST_ACCOUNT_ID")?;
    let snapshot = client.export_session().map_err(|_| "session export")?;
    let jar = cookie_store::serde::json::load(snapshot.cookies_json.as_bytes())
        .map_err(|_| "session import")?;
    let http = Client::builder()
        .cookie_provider(Arc::new(CookieStoreMutex::new(jar)))
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .user_agent(dm_api::DlsiteClientConfig::default().user_agent)
        .build()
        .map_err(|_| "HTTP client")?;
    let v3_count = client
        .content_count(Default::default())
        .await
        .map_err(|_| "v3 count")?;
    let count = read(
        "v4 count",
        http.get(format!("{PLAY}/v4/content/count?last=0")),
    )
    .await?;
    let v4_count: ContentCount = serde_json::from_value(count).map_err(|_| "v4 count shape")?;
    println!(
        "(page_limit, concurrency) v3={:?}, v4={:?}",
        (v3_count.page_limit, v3_count.concurrency),
        (v4_count.page_limit, v4_count.concurrency)
    );
    println!(
        "count: same totals={} same limits={}",
        (v3_count.user, v3_count.production) == (v4_count.user, v4_count.production),
        (v3_count.page_limit, v3_count.concurrency) == (v4_count.page_limit, v4_count.concurrency)
    );

    let v3_sales = client
        .sales(Default::default())
        .await
        .map_err(|_| "v3 sales")?;
    let rows = read(
        "v4 sales",
        http.get(format!("{PLAY}/v4/content/sales?last=0")),
    )
    .await?;
    let v4_sales: Vec<Purchase> = serde_json::from_value(rows).map_err(|_| "v4 sales shape")?;
    let same_sales = sales(&v3_sales) == sales(&v4_sales);
    println!(
        "sales: same length={} same work/date pairs={}",
        v3_sales.len() == v4_sales.len(),
        same_sales
    );

    if v4_count.production > 0 {
        let data = read(
            "v4 products",
            http.get(format!("{PLAY}/v4/content/products?page=1&last=0")),
        )
        .await?;
        println!("products: works array={}", data["works"].is_array());
    }
    let ids = sample(&v4_sales, v4_count.page_limit.unwrap_or(1).min(100));
    if ids.is_empty() {
        return Err("no purchase sample");
    }
    let old = client.works(&ids).await.map_err(|_| "v3 works")?;
    let data = read(
        "v4 works",
        http.post(format!("{PLAY}/v4/content/works"))
            .json(&json!({"worknos":ids})),
    )
    .await?;
    let rows = data["works"].as_array().ok_or("v4 works shape")?;
    let mut new = BTreeMap::new();
    for row in rows {
        let item = project(row)?;
        if new.insert(item.id.clone(), item).is_some() {
            return Err("duplicate work");
        }
    }
    println!(
        "works requested={} returned v3={} v4={}",
        ids.len(),
        old.len(),
        new.len()
    );
    let old_ids: BTreeSet<_> = old.iter().map(|w| &w.id).collect();
    if old_ids.len() != old.len() || !old_ids.iter().copied().eq(new.keys()) || old.is_empty() {
        return Err("empty or inconsistent work sets");
    }
    let mut differences = BTreeMap::<&str, usize>::new();
    for a in &old {
        let b = &new[&a.id];
        for (key, same) in [
            ("name", a.name == b.name),
            ("maker", a.maker == b.maker),
            ("type", a.work_kind == b.work_kind),
            ("age", a.age_category == b.age_category),
            ("genres", a.genre_ids == b.genre_ids),
            ("images", a.thumbnail == b.thumbnail),
            ("tags", a.tags == b.tags),
            ("size", a.content_size == b.content_size),
            ("registered", a.registered_at == b.registered_at),
            ("published", a.published_at == b.published_at),
            ("updated", a.updated_at == b.updated_at),
        ] {
            if !same {
                *differences.entry(key).or_default() += 1;
            }
        }
    }
    println!("projected field differences: {differences:?}");
    let id = &old[0].id;
    let mut url = url::Url::parse("https://play.dlsite.com/api/v4/work/").unwrap();
    url.path_segments_mut()
        .unwrap()
        .pop_if_empty()
        .push(id.as_ref());
    let single = read("v4 work", http.get(url)).await?;
    if single["workno"].as_str() != Some(id.as_ref()) {
        return Err("single work mismatch");
    }
    println!(
        "single sales_date matches purchase={}",
        serde_json::from_value::<Purchase>(single).is_ok_and(|p| v4_sales.contains(&p))
    );
    if !differences.is_empty()
        || v3_count.user != v4_count.user
        || v3_count.production != v4_count.production
        || !same_sales
    {
        return Err("content mismatch");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compare_sales_without_order_but_keep_duplicate_counts() {
        let a = Purchase {
            id: WorkId::from("A"),
            purchased_at: chrono::DateTime::UNIX_EPOCH,
        };
        let b = Purchase {
            id: WorkId::from("B"),
            ..a.clone()
        };
        let rows = [a.clone(), b.clone(), a.clone()];
        assert_eq!(sales(&rows), sales(&[b.clone(), a.clone(), a.clone()]));
        assert_ne!(sales(&rows), sales(&[a.clone(), b.clone(), b.clone()]));
        assert_eq!(sample(&rows, 100), vec![a.id, b.id]);
        assert!(sample(&[], 100).is_empty());
    }

    #[test]
    fn projection_uses_original_maker_and_release_date() {
        let mut row = json!({"workno":"RJ000001","name":{"en_US":"Sample"},"maker":{"id":"new","name":{}},
            "original_maker":{"id":"old","name":{}},"work_type":"SOU","age":"all",
            "images":{"main":"https://example.org/main","thumb":"https://example.org/thumb"},
            "sales_date":null,"release_date":"2026-01-01T00:00:00Z","pc_file_size":123,
            "tags":[{"classification":"genre","name":"sample"}]});
        let item = project(&row).unwrap();
        assert_eq!(item.maker.id, "old");
        assert_eq!(item.tags[0].key, "genre");
        assert!(item.published_at.is_some());
        assert_eq!(item.content_size, Some(123));
        row["original_maker"] = Value::Null;
        row["release_date"] = Value::Null;
        let item = project(&row).unwrap();
        assert_eq!(item.maker.id, "new");
        assert!(item.published_at.is_none());
    }
}

use super::*;

fn hidden() -> ProductListQuery {
    ProductListQuery {
        hidden_only: true,
        ..Default::default()
    }
}

#[tokio::test]
async fn visibility_survives_upgrade_sync_multiple_owners_and_restart() -> Result<()> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.sqlite");
    let db = Storage::open(&path).await?;
    MIGRATOR.run_to(20261217000000, &db.pool).await?;
    let sync = |account, run| {
        sync_commit(
            account,
            run,
            vec![
                work("RJ000001", "Original", "One", "2026-01-01"),
                work("RJ000002", "Other", "Two", "2026-01-02"),
            ],
            vec![
                account_work("RJ000001", "2026-02-01"),
                account_work("RJ000002", "2026-02-02"),
            ],
        )
    };
    db.save_account(&account("a", "First")).await?;
    db.commit_account_sync(&sync("a", "one")).await?;
    db.set_work_custom_tags("RJ000001", &["Rare".into()])
        .await?;
    db.run_migrations().await?;
    assert_eq!(db.list_products(&Default::default()).await?.total_count, 2);
    assert_eq!(db.list_products(&hidden()).await?.total_count, 0);
    db.set_work_hidden("RJ000001", true).await?;
    db.set_work_hidden("RJ000001", true).await?;
    db.save_account(&account("b", "Second")).await?;
    db.commit_account_sync(&sync("b", "two")).await?;
    db.commit_account_sync(&sync("a", "three")).await?;
    db.pool.close().await;

    let db = Storage::open(&path).await?;
    db.run_migrations().await?;
    let page = db
        .list_products(&ProductListQuery {
            limit: 1,
            sort: ProductSort::TitleAsc,
            ..Default::default()
        })
        .await?;
    assert_eq!(page.total_count, 1);
    assert_eq!(page.products[0].work_id, "RJ000002");
    let facets = db.product_filter_facets(&Default::default()).await?;
    assert_eq!(facets.makers.len(), 1);
    assert_eq!(facets.makers[0].name, "Two");
    assert!(facets.custom_tags.is_empty());
    let facets = db.product_filter_facets(&hidden()).await?;
    assert_eq!(facets.makers.len(), 1);
    assert_eq!(facets.makers[0].name, "One");
    assert_eq!(facets.custom_tags[0].name, "Rare");
    assert_eq!(facets.custom_tags[0].count, 1);

    for term in ["Original", "Rare", "RJ000001"] {
        let mut query = ProductListQuery {
            search: Some(term.into()),
            ..Default::default()
        };
        assert_eq!(db.list_products(&query).await?.total_count, 0);
        query.hidden_only = true;
        let page = db.list_products(&query).await?;
        assert_eq!(page.total_count, 1);
        assert_eq!(page.products[0].owners.len(), 2);
    }
    db.set_work_hidden("RJ000001", false).await?;
    assert_eq!(db.list_products(&Default::default()).await?.total_count, 2);
    assert_eq!(db.list_products(&hidden()).await?.total_count, 0);
    assert!(matches!(
        db.set_work_hidden("absent", true).await,
        Err(StorageError::NotFound { .. })
    ));
    Ok(())
}

#[tokio::test]
async fn hiding_local_work_keeps_download_and_source_filter() -> Result<()> {
    let db = migrated_storage().await?;
    let item = work("RJ000001", "Local", "One", "2026-01-01");
    let mut tx = db.begin_write().await?;
    tx.upsert_work(&item).await?;
    tx.commit().await?;
    sqlx::query("INSERT INTO work_downloads(work_id, status, local_path, unpack_policy, bytes_received, updated_at) VALUES ('RJ000001','downloaded','/library/example','manual',10,'2026-12-18')")
        .execute(&db.pool).await?;
    let original = db.work_download_state("RJ000001").await?;
    db.set_work_hidden("RJ000001", true).await?;
    assert_eq!(db.list_products(&Default::default()).await?.total_count, 0);
    let query = ProductListQuery {
        source_groups: vec![ProductSourceGroup::LocalOnly],
        ..hidden()
    };
    assert_eq!(db.list_products(&query).await?.total_count, 1);
    db.set_work_hidden("RJ000001", false).await?;
    assert_eq!(db.work_download_state("RJ000001").await?, original);
    assert_eq!(db.list_products(&Default::default()).await?.total_count, 1);
    Ok(())
}

//! Shared by the opt-in API and download tests and examples.
pub fn restore(client: &dm_api::DlsiteClient) -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var("DMSITE_TEST_VAULT")?;
    let id = std::env::var("DMSITE_TEST_ACCOUNT_ID")?;
    let cookies_json =
        dm_credentials::LocalCredentialStore::read_session(std::path::Path::new(&path), &id)?
            .ok_or("Sign in to this account in DLsite Manager first")?;
    client.import_session(&dm_api::SessionSnapshot { cookies_json })?;
    Ok(())
}

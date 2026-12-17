use super::*;
use dm_api::web_session::WebSession;

#[async_trait]
pub trait WebLogin: Send + Sync {
    async fn sign_in(&self, label: &str) -> Result<WebSession>;
}

#[async_trait]
pub trait DlsiteAuthSource {
    async fn restore_session(&self, session: &SessionSnapshot) -> Result<()>;
    async fn customer_id(&self) -> Result<Option<String>>;
}

impl Library {
    pub async fn add_account(&self, label: String, login: &dyn WebLogin) -> Result<Account> {
        let session = login.sign_in(&label).await?;
        self.insert_account(format!("account-{}", Uuid::new_v4()), label, session)
            .await
    }

    pub(super) async fn insert_account(
        &self,
        id: String,
        label: String,
        session: WebSession,
    ) -> Result<Account> {
        if self
            .accounts()
            .await?
            .iter()
            .any(|a| a.customer_id == session.customer_id)
        {
            return Err(LibraryError::Login(
                "This DLsite account has already been added.",
            ));
        }
        let key = CredentialRef::account_session(&id)?;
        let account = AccountUpsert {
            id,
            label,
            customer_id: session.customer_id,
            enabled: true,
        };
        self.credentials
            .save_session(&key, &session.snapshot.cookies_json)?;
        if let Err(error) = self.storage.save_account(&account).await {
            self.credentials.delete_session(&key)?;
            return Err(error.into());
        }
        self.find_account(&account.id).await
    }

    pub async fn rename_account(&self, id: &str, label: String) -> Result<Account> {
        let lock = self.login_lock(id);
        let _guard = lock.lock().await;
        let account = self.find_account(id).await?;
        self.storage
            .save_account(&AccountUpsert {
                id: account.id,
                customer_id: account.customer_id,
                label,
                enabled: account.enabled,
            })
            .await?;
        self.find_account(id).await
    }

    pub fn has_session(&self, account: &Account) -> Result<bool> {
        Ok(self
            .credentials
            .load_session(&CredentialRef::account_session(&account.id)?)?
            .is_some())
    }

    pub(super) async fn authenticate_account<S: DlsiteAuthSource + Sync>(
        &self,
        account: &Account,
        login: Option<&dyn WebLogin>,
        token: Option<&CancellationToken>,
        source: &S,
    ) -> Result<()> {
        let lock = self.login_lock(&account.id);
        let _guard = acquire_login_lock(&lock, token).await?;
        let account = self.find_account(&account.id).await?;
        if !account.enabled {
            return Err(LibraryError::AccountDisabled(account.id));
        }
        let key = CredentialRef::account_session(&account.id)?;
        let mut restored = false;
        if let Some(cookies_json) = self.credentials.load_session(&key)? {
            match cancellable(
                source.restore_session(&SessionSnapshot { cookies_json }),
                token,
            )
            .await
            {
                Ok(()) => {
                    if let Some(id) = cancellable(source.customer_id(), token).await? {
                        restored = id == account.customer_id;
                    }
                }
                Err(error) if error.is_cancelled() => return Err(error),
                Err(_) => {}
            }
            if !restored {
                self.credentials.delete_session(&key)?;
            }
        }
        if !restored {
            let login = login.ok_or(LibraryError::Login("Sign in to DLsite again."))?;
            let session = cancellable(login.sign_in(&account.label), token).await?;
            if session.customer_id != account.customer_id {
                return Err(LibraryError::Login(
                    "Signed in to a different DLsite account. Retry with the original account.",
                ));
            }
            cancellable(source.restore_session(&session.snapshot), token).await?;
            self.credentials
                .save_session(&key, &session.snapshot.cookies_json)?;
        }
        check_cancelled(token)?;
        self.storage
            .record_account_login(&account.id, &now_string())
            .await?;
        Ok(())
    }

    pub(super) fn login_lock(&self, account_id: &str) -> Arc<tokio::sync::Mutex<()>> {
        self.login_locks
            .lock()
            .expect("login lock registry is poisoned")
            .entry(account_id.to_owned())
            .or_default()
            .clone()
    }
}

/// How often a task waiting on the per-account login lock re-checks its cancellation token.
/// `CancellationToken` is a flag rather than a future, so waiting on it means polling.
const LOGIN_LOCK_CANCELLATION_POLL: Duration = Duration::from_millis(200);

/// Waits for the per-account login lock while still observing cancellation.
///
/// The holder may be sitting on an open login window, so a queued job that waits here
/// unconditionally would not react to Cancel until that dialog's own timeout expired.
pub(super) async fn acquire_login_lock<'a>(
    lock: &'a tokio::sync::Mutex<()>,
    cancellation_token: Option<&CancellationToken>,
) -> Result<tokio::sync::MutexGuard<'a, ()>> {
    cancellable(async { Ok(lock.lock().await) }, cancellation_token).await
}

fn check_cancelled(token: Option<&CancellationToken>) -> Result<()> {
    if token.is_some_and(CancellationToken::is_cancelled) {
        Err(LibraryError::Cancelled)
    } else {
        Ok(())
    }
}

async fn cancellable<T>(
    future: impl std::future::Future<Output = Result<T>>,
    token: Option<&CancellationToken>,
) -> Result<T> {
    check_cancelled(token)?;
    let Some(token) = token else {
        return future.await;
    };
    tokio::select! {
        biased;
        () = wait_for_cancellation(token) => Err(LibraryError::Cancelled),
        result = future => { check_cancelled(Some(token))?; result }
    }
}

async fn wait_for_cancellation(cancellation_token: &CancellationToken) {
    while !cancellation_token.is_cancelled() {
        tokio::time::sleep(LOGIN_LOCK_CANCELLATION_POLL).await;
    }
}

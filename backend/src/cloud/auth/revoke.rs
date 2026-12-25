//! Taking an app password back.

use super::Auth;
use crate::cloud::store::Store;
use crate::cloud::store::StoreError;
use losos_db::params;

impl Auth {
    pub(crate) fn revoke(store: &Store, login: &str, id: i64) -> Result<bool, StoreError> {
        store.with_db(|db| {
            Ok(db.execute(
                "DELETE FROM app_passwords WHERE login = ?1 AND id = ?2",
                params![login, id],
            )? > 0)
        })
    }
}

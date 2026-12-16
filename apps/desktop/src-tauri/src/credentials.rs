//! The gateway installation token lives in the operating system's credential
//! store (Windows Credential Manager), never in the SQLite database, a config
//! file, or the webview. On Linux, used only for development and CI, the
//! kernel keyring is used; it does not survive a reboot.

use keyring_core::{Entry, Error};
use std::sync::OnceLock;

const SERVICE: &str = "org.marketrisklab.desktop";
const ACCOUNT: &str = "ai-gateway-installation-token";

static STORE_READY: OnceLock<Result<(), String>> = OnceLock::new();

fn init_store() -> Result<(), String> {
    STORE_READY
        .get_or_init(|| {
            #[cfg(target_os = "windows")]
            {
                let store =
                    windows_native_keyring_store::Store::new().map_err(|e| e.to_string())?;
                keyring_core::set_default_store(store);
                Ok(())
            }
            #[cfg(target_os = "linux")]
            {
                let store =
                    linux_keyutils_keyring_store::Store::new().map_err(|e| e.to_string())?;
                keyring_core::set_default_store(store);
                Ok(())
            }
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            {
                Err("no supported credential store on this platform".to_string())
            }
        })
        .clone()
}

fn entry() -> Result<Entry, String> {
    init_store()?;
    Entry::new(SERVICE, ACCOUNT).map_err(|e| format!("credential store unavailable: {e}"))
}

/// Returns the saved token, or `None` when none is saved.
pub fn load_token() -> Result<Option<String>, String> {
    match entry()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("could not read the saved gateway token: {e}")),
    }
}

pub fn save_token(token: &str) -> Result<(), String> {
    entry()?
        .set_password(token)
        .map_err(|e| format!("could not save the gateway token: {e}"))
}

pub fn delete_token() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("could not remove the gateway token: {e}")),
    }
}

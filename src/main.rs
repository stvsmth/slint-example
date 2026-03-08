slint::include_modules!();

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

const LOREM_IPSUM: &str = "\
Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut \
labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris \
nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt \
in culpa qui officia deserunt mollit anim id est laborum.\n\n\
Curabitur pretium tincidunt lacus. Nulla gravida orci a odio. Nullam varius, turpis et commodo \
pharetra, est eros bibendum elit, nec luctus magna felis sollicitudin mauris. Integer in mauris eu \
nibh euismod gravida. Duis ac tellus et risus vulputate vehicula. Donec lobortis risus a elit. \
Etiam tempor. Ut ullamcorper, ligula ut dictum pharetra, nisi nunc fringilla magna, in commodo \
elit erat nec turpis. Ut pharetra augue nec augue. Nam elit agna, endrerit sit amet, tincidunt ac, \
viverra sed, nulla.\n\n\
Donec porta diam eu massa. Quisque diam lorem, interdum vitae, dapibus ac, scelerisque vitae, \
pede. Donec eget tellus non erat lacinia fermentum. Donec in velit vel ipsum auctor pulvinar. \
Vestibulum iaculis lacinia est. Proin dictum elementum velit. Fusce euismod consequat ante. Lorem \
ipsum dolor sit amet, consectetuer adipiscing elit. Pellentesque sed dolor. Aliquam congue \
fermentum nisl. Mauris accumsan nulla vel diam.\n\n\
Sed in lacus ut enim adipiscing aliquet. Nulla venenatis. In pede mi, aliquet sit amet, euismod \
in, auctor ut, ligula. Aliquam dapibus tincidunt metus. Praesent justo dolor, lobortis quis, \
lobortis dignissim, pulvinar ac, lorem. Vestibulum sed ante. Donec sagittis euismod purus. Sed ut \
perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam \
rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta \
sunt explicabo.";

const AUTH_INVALID_CREDENTIALS: &str = "Invalid username or password";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct SavedCredential {
    company: String,
    username: String,
}

const KEYRING_SERVICE: &str = "icapmon";

impl SavedCredential {
    fn display_label(&self) -> String {
        format!("{} @ {}", self.username, self.company)
    }

    fn keyring_key(&self) -> String {
        format!("{}@{}", self.username, self.company)
    }

    fn store_password(&self, password: &str) {
        match keyring::Entry::new(KEYRING_SERVICE, &self.keyring_key()) {
            Ok(entry) => {
                if let Err(e) = entry.set_password(password) {
                    eprintln!("Failed to store password in keyring: {e}");
                }
            }
            Err(e) => eprintln!("Failed to create keyring entry: {e}"),
        }
    }

    fn load_password(&self) -> Option<String> {
        keyring::Entry::new(KEYRING_SERVICE, &self.keyring_key())
            .ok()
            .and_then(|entry| entry.get_password().ok())
    }
}

fn credentials_path() -> PathBuf {
    let config = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    config.join("icapmon").join("credentials.json")
}

fn load_credentials() -> Vec<SavedCredential> {
    let path = credentials_path();
    match std::fs::read_to_string(&path) {
        Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn save_credentials(creds: &[SavedCredential]) {
    let path = credentials_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(data) = serde_json::to_string_pretty(creds) {
        if let Err(e) = std::fs::write(&path, data) {
            eprintln!("Failed to save credentials: {e}");
        }
    }
}

/// Mock auth POST — returns 401 for "wrongpassword", 200 otherwise.
fn mock_authenticate(_company: &str, _username: &str, password: &str) -> Result<(), (u16, String)> {
    // TODO: POST to auth endpoint with basic auth
    // let url = format!("https://{}.example.com/api/auth", company);
    // let credentials = base64::encode(format!("{}:{}", username, password));
    // ... HTTP request with Authorization: Basic {credentials}
    if password == "wrongpassword" {
        Err((401, AUTH_INVALID_CREDENTIALS.to_string()))
    } else {
        Ok(())
    }
}

/// Maps an auth result to (logged_in, error_message) for UI state updates.
fn login_result_to_state(result: Result<(), (u16, String)>) -> (bool, slint::SharedString) {
    match result {
        Ok(()) => (true, Default::default()),
        Err((_status, msg)) => (false, msg.into()),
    }
}

fn set_credential_labels(app: &App, creds: &[SavedCredential]) {
    let labels: Vec<slint::SharedString> = creds.iter().map(|c| c.display_label().into()).collect();
    let model = std::rc::Rc::new(slint::VecModel::from(labels));
    app.set_saved_credential_labels(model.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_succeeds_with_valid_password() {
        assert!(mock_authenticate("acme", "user", "correctpassword").is_ok());
    }

    #[test]
    fn auth_fails_with_wrong_password() {
        let err = mock_authenticate("acme", "user", "wrongpassword").unwrap_err();
        assert_eq!(err.0, 401);
        assert_eq!(err.1, AUTH_INVALID_CREDENTIALS);
    }

    #[test]
    fn auth_succeeds_with_empty_password() {
        assert!(mock_authenticate("acme", "user", "").is_ok());
    }

    #[test]
    fn credential_display_label() {
        let cred = SavedCredential {
            company: "acme".into(),
            username: "jdoe".into(),
        };
        assert_eq!(cred.display_label(), "jdoe @ acme");
    }

    #[test]
    fn credential_roundtrip() {
        let creds = vec![
            SavedCredential {
                company: "acme".into(),
                username: "alice".into(),
            },
            SavedCredential {
                company: "globex".into(),
                username: "bob".into(),
            },
        ];
        let json = serde_json::to_string(&creds).unwrap();
        let loaded: Vec<SavedCredential> = serde_json::from_str(&json).unwrap();
        assert_eq!(creds, loaded);
    }

    slint::slint! {
        import { LoginDialog } from "../ui/login.slint";

        export component TestApp inherits Window {
            width: 400px;
            height: 400px;

            in-out property <bool> logged-in: false;
            in-out property <string> login-error: "";
            in-out property <string> login-company: "";
            in-out property <string> login-username: "";
            in-out property <string> login-password: "";
            in-out property <[string]> saved-credential-labels: [];

            callback login(string, string, string, bool);
            callback credential-selected(int);

            if !logged-in: LoginDialog {
                error-message: root.login-error;
                saved-credentials: root.saved-credential-labels;
                company <=> root.login-company;
                username <=> root.login-username;
                password <=> root.login-password;
                login(company, username, password, remember) => {
                    root.login(company, username, password, remember);
                }
                credential-selected(index) => {
                    root.credential-selected(index);
                }
            }
        }
    }

    #[test]
    fn ui_login_and_credential_selection() {
        let app = TestApp::new().unwrap();

        // --- credential selection ---
        let creds = vec![
            SavedCredential {
                company: "acme".into(),
                username: "alice".into(),
            },
            SavedCredential {
                company: "globex".into(),
                username: "bob".into(),
            },
        ];

        let labels: Vec<slint::SharedString> =
            creds.iter().map(|c| c.display_label().into()).collect();
        let model = Rc::new(slint::VecModel::from(labels));
        app.set_saved_credential_labels(model.into());

        let creds = Rc::new(creds);
        let creds_clone = creds.clone();
        let app_weak = app.as_weak();
        app.on_credential_selected(move |index| {
            let app = app_weak.upgrade().unwrap();
            if let Some(cred) = creds_clone.get(index as usize) {
                app.set_login_company(cred.company.as_str().into());
                app.set_login_username(cred.username.as_str().into());
            }
        });

        app.invoke_credential_selected(1);
        assert_eq!(app.get_login_company(), "globex");
        assert_eq!(app.get_login_username(), "bob");

        app.invoke_credential_selected(0);
        assert_eq!(app.get_login_company(), "acme");
        assert_eq!(app.get_login_username(), "alice");

        // --- login flow ---
        let app_weak = app.as_weak();
        app.on_login(move |company, username, password, _remember| {
            let app = app_weak.upgrade().unwrap();
            let (logged_in, error) =
                login_result_to_state(mock_authenticate(&company, &username, &password));
            app.set_logged_in(logged_in);
            app.set_login_error(error);
        });

        assert!(!app.get_logged_in());
        assert_eq!(app.get_login_error(), "");

        app.invoke_login("acme".into(), "user".into(), "wrongpassword".into(), false);
        assert!(!app.get_logged_in());
        assert_eq!(app.get_login_error(), AUTH_INVALID_CREDENTIALS);

        app.invoke_login("acme".into(), "user".into(), "goodpass".into(), false);
        assert!(app.get_logged_in());
        assert_eq!(app.get_login_error(), "");
    }
}

fn main() {
    let app = App::new().unwrap();

    let creds = Rc::new(RefCell::new(load_credentials()));
    set_credential_labels(&app, &creds.borrow());

    let creds_clone = creds.clone();
    let app_weak = app.as_weak();
    app.on_credential_selected(move |index| {
        let app = app_weak.upgrade().unwrap();
        let creds = creds_clone.borrow();
        if let Some(cred) = creds.get(index as usize) {
            app.set_login_company(cred.company.as_str().into());
            app.set_login_username(cred.username.as_str().into());
            let pw = cred.load_password().unwrap_or_default();
            app.set_login_password(pw.into());
        }
    });

    let creds_clone = creds.clone();
    let app_weak = app.as_weak();
    app.on_login(move |company, username, password, remember| {
        let app = app_weak.upgrade().unwrap();
        let result = mock_authenticate(&company, &username, &password);
        if let Err((status, ref msg)) = result {
            eprintln!("Auth failed ({status}): {msg}");
        }
        let (logged_in, error) = login_result_to_state(result);
        app.set_logged_in(logged_in);
        app.set_login_error(error);

        if logged_in && remember {
            let new_cred = SavedCredential {
                company: company.to_string(),
                username: username.to_string(),
            };
            new_cred.store_password(&password);
            let mut creds = creds_clone.borrow_mut();
            if !creds.contains(&new_cred) {
                creds.push(new_cred);
                save_credentials(&creds);
                set_credential_labels(&app, &creds);
            }
        }
    });

    let app_weak = app.as_weak();
    app.on_toggle_running(move || {
        let app = app_weak.upgrade().unwrap();
        let is_running = !app.get_running();
        app.set_running(is_running);
        if is_running {
            app.set_content_text(LOREM_IPSUM.into());
        }
    });

    app.run().unwrap();
}

slint::include_modules!();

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

    slint::slint! {
        import { LoginDialog } from "../ui/login.slint";

        export component TestApp inherits Window {
            width: 400px;
            height: 400px;

            in-out property <bool> logged-in: false;
            in-out property <string> login-error: "";

            callback login(string, string, string);

            if !logged-in: LoginDialog {
                error-message: root.login-error;
                login(company, username, password) => {
                    root.login(company, username, password);
                }
            }
        }
    }

    #[test]
    fn ui_login_flow() {
        let app = TestApp::new().unwrap();
        let app_weak = app.as_weak();
        app.on_login(move |company, username, password| {
            let app = app_weak.upgrade().unwrap();
            let (logged_in, error) = login_result_to_state(mock_authenticate(&company, &username, &password));
            app.set_logged_in(logged_in);
            app.set_login_error(error);
        });

        // starts on login screen
        assert!(!app.get_logged_in());
        assert_eq!(app.get_login_error(), "");

        // wrong password shows error, stays on login
        app.invoke_login("acme".into(), "user".into(), "wrongpassword".into());
        assert!(!app.get_logged_in());
        assert_eq!(app.get_login_error(), AUTH_INVALID_CREDENTIALS);

        // correct password clears error and logs in
        app.invoke_login("acme".into(), "user".into(), "goodpass".into());
        assert!(app.get_logged_in());
        assert_eq!(app.get_login_error(), "");
    }
}

fn main() {
    let app = App::new().unwrap();

    let app_weak = app.as_weak();
    app.on_login(move |company, username, password| {
        let app = app_weak.upgrade().unwrap();
        let result = mock_authenticate(&company, &username, &password);
        if let Err((status, ref msg)) = result {
            eprintln!("Auth failed ({status}): {msg}");
        }
        let (logged_in, error) = login_result_to_state(result);
        app.set_logged_in(logged_in);
        app.set_login_error(error);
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

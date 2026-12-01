use std::{env, time::Duration};

use keyring::{Entry, Error as KeyringError};
use reqwest::{
    StatusCode, Url,
    blocking::{Client as HttpClient, RequestBuilder, Response},
    header::{ACCEPT, CONTENT_TYPE},
    redirect::Policy,
};
use serde::{Deserialize, Serialize};

const DEFAULT_API_URL: &str = "https://api.xaxvs.dev";
const SERVICE: &str = "dev.xaxvs.rmvconflicts";
const TOKEN_ACCOUNT: &str = "auth_token";
const WHITELIST_ACCOUNT: &str = "whitelist_key";

#[derive(Serialize)]
struct LoginRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Registration<'a> {
    display_name: &'a str,
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
    user: Option<LoginProfile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginProfile {
    display_name: Option<String>,
    email: Option<String>,
}

#[derive(Deserialize)]
struct UserResponse {
    #[serde(rename = "id")]
    _id: i64,
    #[serde(flatten)]
    account: Account,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub email: String,
    pub display_name: Option<String>,
}

#[derive(Deserialize)]
struct SessionError {
    status: Option<u16>,
    path: Option<String>,
    code: Option<String>,
}

#[derive(Clone)]
pub struct Client {
    http: HttpClient,
    base_url: String,
    service: String,
}

impl Client {
    pub fn new() -> Result<Self, String> {
        let base = match env::var("RMVCONFLICTS_API_URL") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => DEFAULT_API_URL.to_owned(),
            Err(env::VarError::NotUnicode(_)) => return Err("Invalid API URL.".into()),
        };
        Self::with_base_url(&base)
    }

    fn with_base_url(base: &str) -> Result<Self, String> {
        let url = Url::parse(base.trim()).map_err(|_| "Invalid API URL.")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(
                "Use an HTTP or HTTPS API URL without credentials, a query, or a fragment.".into(),
            );
        }
        let base_url = url.as_str().trim_end_matches('/').to_owned();
        // Keep the old client's credentials for its original server. A local
        // development server must never receive a token saved for production.
        let service = if base_url == DEFAULT_API_URL {
            SERVICE.to_owned()
        } else {
            format!("{SERVICE}/{base_url}")
        };
        let http = HttpClient::builder()
            .timeout(Duration::from_secs(20))
            .redirect(Policy::none())
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            base_url,
            service,
        })
    }

    fn entry(&self, account: &str) -> Result<Entry, String> {
        Entry::new(&self.service, account).map_err(storage_error)
    }

    fn load(&self, account: &str) -> Result<Option<String>, String> {
        match self.entry(account)?.get_password() {
            Ok(value) if !value.trim().is_empty() => Ok(Some(value)),
            Ok(_) | Err(KeyringError::NoEntry) => Ok(None),
            Err(e) => Err(storage_error(e)),
        }
    }

    fn clear(&self, account: &str) -> Result<(), String> {
        match self.entry(account)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(e) => Err(storage_error(e)),
        }
    }

    pub fn check_session(&self) -> Result<bool, String> {
        self.current_account().map(|account| account.is_some())
    }

    pub fn current_account(&self) -> Result<Option<Account>, String> {
        let Some(token) = self.load(TOKEN_ACCOUNT)? else {
            return Ok(None);
        };
        let request = self
            .http
            .get(format!("{}/desktop/me", self.base_url))
            .bearer_auth(token);
        let account = session_account(send(request)?)?;
        if account.is_none() {
            self.clear(TOKEN_ACCOUNT)?;
        }
        Ok(account)
    }

    pub fn login(&self, email: &str, password: &str) -> Result<(), String> {
        self.login_account(email, password).map(drop)
    }

    pub fn login_account(&self, email: &str, password: &str) -> Result<Account, String> {
        let request = self
            .http
            .post(format!("{}/desktop/login", self.base_url))
            .json(&LoginRequest {
                email: email.trim(),
                password,
            });
        let response = send(request)?;
        match response.status() {
            StatusCode::OK | StatusCode::CREATED => {
                let data: LoginResponse = response
                    .json()
                    .map_err(|_| "The desktop API returned an invalid sign-in response. Check the server deployment.")?;
                if data.token.trim().is_empty() {
                    return Err("The server returned an empty session token.".into());
                }
                self.entry(TOKEN_ACCOUNT)?
                    .set_password(&data.token)
                    .map_err(storage_error)?;
                let profile = data.user.unwrap_or(LoginProfile {
                    display_name: None,
                    email: None,
                });
                Ok(Account {
                    email: profile.email.unwrap_or_else(|| email.trim().to_owned()),
                    display_name: profile.display_name,
                })
            }
            StatusCode::UNAUTHORIZED => Err("Invalid email or password.".into()),
            status => Err(desktop_error("Sign-in", status)),
        }
    }

    pub fn register(&self, username: &str, email: &str, password: &str) -> Result<(), String> {
        self.register_account(username, email, password).map(drop)
    }

    pub fn register_account(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<Account, String> {
        let request = self
            .http
            .post(format!("{}/desktop/register", self.base_url))
            .json(&Registration {
                display_name: username.trim(),
                email: email.trim(),
                password,
            });
        let response = send(request)?;
        match response.status() {
            StatusCode::CREATED | StatusCode::OK => {
                let account = read_user(response)?;
                self.login(email, password)
                    .map(|()| account)
                    .map_err(|e| format!("Your account was created. Please sign in. {e}"))
            }
            StatusCode::CONFLICT => Err("An account with that email or username already exists.".into()),
            StatusCode::BAD_REQUEST => Err("Check your username, email, and password. Use 8–72 characters with a number and a special character for your password.".into()),
            status => Err(desktop_error("Registration", status)),
        }
    }

    pub fn logout(&self) -> Result<(), String> {
        self.clear(TOKEN_ACCOUNT)
    }

    /// The original client exposed this command separately from user sign-in.
    pub fn check_whitelisted(&self, authenticate: Option<&str>) -> Result<u16, String> {
        let key = match authenticate.map(str::trim).filter(|k| !k.is_empty()) {
            Some(value) => value.to_owned(),
            None => match self.load(WHITELIST_ACCOUNT)? {
                Some(saved) => saved,
                None => return Ok(401),
            },
        };
        let request = self
            .http
            .post(format!("{}/auth", self.base_url))
            .bearer_auth(&key);
        let status = send(request)?.status();
        match status {
            StatusCode::OK => self
                .entry(WHITELIST_ACCOUNT)?
                .set_password(&key)
                .map_err(storage_error)?,
            StatusCode::UNAUTHORIZED => self.clear(WHITELIST_ACCOUNT)?,
            _ => {}
        }
        Ok(status.as_u16())
    }
}

fn send(request: RequestBuilder) -> Result<Response, String> {
    let response = request
        .header(ACCEPT, "application/json")
        .send()
        .map_err(request_error)?;
    check_gateway_response(response)
}

fn check_gateway_response(response: Response) -> Result<Response, String> {
    let status = response.status();
    let headers = response.headers();
    let html = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| {
            let mime = value.trim();
            mime.eq_ignore_ascii_case("text/html")
                || mime.eq_ignore_ascii_case("application/xhtml+xml")
        });
    if html
        || status.is_redirection()
        || headers.contains_key("cf-mitigated")
        || ((status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED)
            && (headers.contains_key("cf-access-domain") || headers.contains_key("cf-access-aud")))
    {
        return Err(format!(
            "The API returned a gateway or web page (HTTP {status}). Ask the server administrator to check that the app's API routes are deployed and reachable."
        ));
    }
    Ok(response)
}

fn read_user(response: Response) -> Result<Account, String> {
    response
        .json::<UserResponse>()
        .map(|user| user.account)
        .map_err(|_| {
            "The desktop API returned an invalid account response. Check the server deployment."
                .into()
        })
}

fn session_account(response: Response) -> Result<Option<Account>, String> {
    let status = response.status();
    match status {
        StatusCode::OK => read_user(response).map(Some),
        StatusCode::UNAUTHORIZED | StatusCode::NOT_FOUND => {
            // Only a recognizable application error can invalidate a saved token.
            // A missing desktop route can also produce a Spring 404 on older servers.
            if let Ok(error) = response.json::<SessionError>() {
                let expired = status == StatusCode::UNAUTHORIZED
                    && error.status == Some(401)
                    && error
                        .path
                        .as_deref()
                        .is_some_and(|p| p.ends_with("/desktop/me"));
                let deleted = status == StatusCode::NOT_FOUND
                    && error.code.as_deref() == Some("USER_NOT_FOUND");
                if expired || deleted {
                    return Ok(None);
                }
            }
            Err(format!(
                "Could not verify the saved session (HTTP {status}). Check that the desktop API is deployed and reachable."
            ))
        }
        status => Err(desktop_error("Session check", status)),
    }
}

fn desktop_error(operation: &str, status: StatusCode) -> String {
    match status {
        StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => format!(
            "{operation} failed (HTTP {status}). Ask the server administrator to check the desktop route and its access policy."
        ),
        _ => format!("{operation} failed (HTTP {status})."),
    }
}

fn request_error(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "The server took too long to respond. Please try again.".into()
    } else {
        format!("Could not reach the server. {}", error.without_url())
    }
}

fn storage_error(error: KeyringError) -> String {
    format!("Could not access your system credential store. {error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        thread,
    };

    #[test]
    fn restored_sessions_require_account_json_and_definite_session_errors() {
        let result = |status, body: &str| {
            let reply = http::Response::builder()
                .status(status)
                .header(CONTENT_TYPE, "application/json")
                .body(body.to_owned())
                .unwrap()
                .into();
            session_account(check_gateway_response(reply)?).map(|account| account.is_some())
        };
        assert!(
            result(
                200,
                r#"{"id":9,"email":"dev@example.test","displayName":"dev"}"#
            )
            .unwrap()
        );
        assert!(result(200, r#"{"status":"ok"}"#).is_err());
        assert!(result(200, "<html>Login</html>").is_err());
        assert!(
            !result(
                401,
                r#"{"status":401,"error":"Unauthorized","path":"/desktop/me"}"#
            )
            .unwrap()
        );
        assert!(
            !result(
                404,
                r#"{"code":"USER_NOT_FOUND","message":"User not found"}"#
            )
            .unwrap()
        );
        assert!(result(401, r#"{"error":"access denied"}"#).is_err());
        assert!(
            result(
                404,
                r#"{"status":404,"error":"Not Found","path":"/desktop/me"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn gateway_responses_never_authenticate_or_expire_a_session() {
        for reply in [
            http::Response::builder()
                .status(200)
                .header(CONTENT_TYPE, "text/html; charset=utf-8"),
            http::Response::builder()
                .status(401)
                .header(CONTENT_TYPE, "TEXT/HTML"),
            http::Response::builder()
                .status(302)
                .header("location", "https://example.cloudflareaccess.com/login"),
            http::Response::builder()
                .status(403)
                .header("cf-access-domain", "example.cloudflareaccess.com"),
            http::Response::builder()
                .status(401)
                .header("cf-access-aud", "example"),
        ] {
            let response = reply.body(String::new()).unwrap().into();
            let error = check_gateway_response(response).unwrap_err();
            assert!(error.contains("server administrator"));
        }
    }

    #[test]
    fn credential_service_follows_the_api_url() {
        let original = Client::with_base_url("https://api.xaxvs.dev:443/").unwrap();
        assert_eq!(original.service, SERVICE);
        let development = Client::with_base_url("http://localhost:8080/api/").unwrap();
        assert_eq!(development.base_url, "http://localhost:8080/api");
        assert_ne!(development.service, original.service);
        assert!(Client::with_base_url("https://example.test/?token=x").is_err());
    }

    #[test]
    fn registration_posts_java_fields_then_signs_in() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let client =
            Client::with_base_url(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let server = thread::spawn(move || {
            for (path, payload, status, reply) in [
                (
                    "/desktop/register",
                    json!({"displayName":"dev","email":"dev@example.test","password":"example!1"}),
                    "201 Created",
                    r#"{"id":7,"email":"dev@example.test"}"#,
                ),
                (
                    "/desktop/login",
                    json!({"email":"dev@example.test","password":"example!1"}),
                    "200 OK",
                    r#"{"token":"","user":{}}"#,
                ),
            ] {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut reader = BufReader::new(&socket);
                let mut request = String::new();
                reader.read_line(&mut request).unwrap();
                assert_eq!(request.trim_end(), format!("POST {path} HTTP/1.1"));
                let mut length = None;
                for line in reader.by_ref().lines() {
                    let line = line.unwrap();
                    if line.is_empty() {
                        break;
                    }
                    if let Some((key, value)) = line.split_once(':')
                        && key.eq_ignore_ascii_case("content-length")
                    {
                        length = Some(value.trim().parse::<usize>().unwrap());
                    }
                }
                let mut body = vec![0; length.unwrap()];
                reader.read_exact(&mut body).unwrap();
                assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), payload);
                write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            }
        });
        let error = client
            .register("dev", "dev@example.test", "example!1")
            .unwrap_err();
        assert!(error.contains("Your account was created"), "{error}");
        assert!(error.contains("empty session token"), "{error}");
        server.join().unwrap();
    }
}

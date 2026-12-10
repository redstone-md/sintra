//! OAuth 2.0 with PKCE against auth.openai.com, the way the Codex CLI signs
//! in (openai/codex, `codex-rs/login`).

use crate::domain::auth::AuthError;
use crate::infrastructure::chatgpt::jwt::Claims;
use crate::infrastructure::chatgpt::unix_now;
use oauth2::basic::{
    BasicErrorResponse, BasicErrorResponseType, BasicRevocationErrorResponse,
    BasicTokenIntrospectionResponse, BasicTokenType,
};
use oauth2::{
    AsyncHttpClient, AuthType, AuthUrl, AuthorizationCode, ClientId, CsrfToken, EndpointNotSet,
    EndpointSet, ExtraTokenFields, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, RefreshToken,
    RequestTokenError, Scope, StandardRevocableToken, StandardTokenResponse, TokenResponse,
    TokenUrl,
};
use serde::{Deserialize, Serialize};
use sintra_config::ChatgptTokens;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

/// The OpenAI identity provider.
pub const ISSUER: &str = "https://auth.openai.com";
/// Public client id of the Codex CLI (`CLIENT_ID` in `codex-rs/login`).
pub const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
/// Port of the browser sign-in callback; the client's redirect allow-list
/// names it.
pub const CALLBACK_PORT: u16 = 1455;
/// Redirect URI of the browser sign-in.
pub const BROWSER_REDIRECT: &str = "http://localhost:1455/auth/callback";
/// Sent as the `originator` of authorize URLs and backend requests.
pub const ORIGINATOR: &str = "sintra";
const SCOPES: [&str; 4] = ["openid", "profile", "email", "offline_access"];
/// Used when the token response states no lifetime and the token no `exp`.
const DEFAULT_LIFETIME_SECS: u64 = 3600;

/// The ID token, which the standard token response does not model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct IdToken {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id_token: Option<String>,
}

impl ExtraTokenFields for IdToken {}

type TokenReply = StandardTokenResponse<IdToken, BasicTokenType>;
type Client = oauth2::Client<
    BasicErrorResponse,
    TokenReply,
    BasicTokenIntrospectionResponse,
    StandardRevocableToken,
    BasicRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

/// A browser sign-in in progress: the URL to open and what checks its callback.
pub struct BrowserLogin {
    /// Authorize URL to open in a browser.
    pub url: String,
    state: CsrfToken,
    verifier: PkceCodeVerifier,
}

impl BrowserLogin {
    /// The authorization code from the URL the browser was redirected to,
    /// after checking its `state`.
    pub fn code_from(&self, redirected: &str) -> Result<String, AuthError> {
        let url = reqwest::Url::parse(redirected.trim())
            .map_err(|_| AuthError::BadCallback("not a URL".into()))?;
        let param = |name: &str| {
            url.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
        };
        if let Some(error) = param("error") {
            return Err(AuthError::Refused(error));
        }
        if param("state").as_deref() != Some(self.state.secret().as_str()) {
            return Err(AuthError::BadCallback("state differs".into()));
        }
        param("code").ok_or_else(|| AuthError::BadCallback("no code".into()))
    }
}

/// Token requests to auth.openai.com.
pub struct ChatgptOAuth {
    client: Client,
    http: reqwest::Client,
}

impl ChatgptOAuth {
    /// Creates the client. A rustls crypto provider must be installed first.
    pub fn new() -> Result<Self, AuthError> {
        // Redirects stay off so a token request is never replayed elsewhere.
        let http = reqwest::Client::builder()
            .user_agent(concat!("sintra/", env!("CARGO_PKG_VERSION")))
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(45))
            .build()
            .map_err(|e| AuthError::Network(e.to_string()))?;
        let invalid = |e: oauth2::url::ParseError| AuthError::Refused(e.to_string());
        let client = oauth2::Client::new(ClientId::new(CLIENT_ID.into()))
            .set_auth_type(AuthType::RequestBody)
            .set_auth_uri(AuthUrl::new(format!("{ISSUER}/oauth/authorize")).map_err(invalid)?)
            .set_token_uri(TokenUrl::new(format!("{ISSUER}/oauth/token")).map_err(invalid)?);
        Ok(Self { client, http })
    }

    /// Starts a browser sign-in with a fresh PKCE pair and state.
    pub fn browser_login(&self) -> BrowserLogin {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let redirect = RedirectUrl::new(BROWSER_REDIRECT.into()).expect("constant URL is valid");
        let (url, state) = self
            .client
            .authorize_url(CsrfToken::new_random)
            .add_scopes(SCOPES.map(|s| Scope::new(s.into())))
            .set_pkce_challenge(challenge)
            .set_redirect_uri(std::borrow::Cow::Owned(redirect))
            .add_extra_param("id_token_add_organizations", "true")
            .add_extra_param("codex_cli_simplified_flow", "true")
            .add_extra_param("originator", ORIGINATOR)
            .url();
        BrowserLogin {
            url: url.into(),
            state,
            verifier,
        }
    }

    /// Exchanges the code of a browser sign-in for tokens.
    pub async fn finish_browser_login(
        &self,
        login: BrowserLogin,
        code: &str,
    ) -> Result<ChatgptTokens, AuthError> {
        self.exchange(code, login.verifier.into_secret(), BROWSER_REDIRECT)
            .await
    }

    /// Exchanges an authorization code and its PKCE verifier for tokens.
    pub(crate) async fn exchange(
        &self,
        code: &str,
        verifier: String,
        redirect: &str,
    ) -> Result<ChatgptTokens, AuthError> {
        let redirect =
            RedirectUrl::new(redirect.into()).map_err(|e| AuthError::Refused(e.to_string()))?;
        let reply = self
            .client
            .exchange_code(AuthorizationCode::new(code.into()))
            .set_pkce_verifier(PkceCodeVerifier::new(verifier))
            .set_redirect_uri(std::borrow::Cow::Owned(redirect))
            .request_async(&TokenHttp(&self.http))
            .await
            .map_err(|e| token_error(e, AuthError::Refused("invalid code".into())))?;
        tokens(&reply, None)
    }

    /// Exchanges the refresh token for new tokens, keeping what the reply
    /// leaves out.
    pub async fn refresh(&self, current: &ChatgptTokens) -> Result<ChatgptTokens, AuthError> {
        let refresh = RefreshToken::new(current.refresh_token.clone());
        let reply = self
            .client
            .exchange_refresh_token(&refresh)
            .request_async(&TokenHttp(&self.http))
            .await
            .map_err(|e| token_error(e, AuthError::Expired))?;
        tokens(&reply, Some(current))
    }

    /// The HTTP client for the device-code endpoints.
    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
    }
}

/// Runs oauth2's token requests on reqwest. A named type, not a closure, so
/// the request future is `Send` and fits the provider port.
struct TokenHttp<'a>(&'a reqwest::Client);

impl<'c> AsyncHttpClient<'c> for TokenHttp<'_> {
    type Error = std::io::Error;
    type Future =
        Pin<Box<dyn Future<Output = Result<oauth2::HttpResponse, Self::Error>> + Send + 'c>>;

    fn call(&'c self, request: oauth2::HttpRequest) -> Self::Future {
        Box::pin(async move {
            let request = reqwest::Request::try_from(request).map_err(std::io::Error::other)?;
            let response = self
                .0
                .execute(request)
                .await
                .map_err(|e| std::io::Error::other(e.without_url()))?;
            let mut builder = oauth2::http::Response::builder().status(response.status());
            for (name, value) in response.headers() {
                builder = builder.header(name, value);
            }
            let body = response
                .bytes()
                .await
                .map_err(|e| std::io::Error::other(e.without_url()))?;
            builder.body(body.to_vec()).map_err(std::io::Error::other)
        })
    }
}

/// Maps a failed token request. The server's error body is not kept: it may
/// echo what was sent.
fn token_error(
    error: RequestTokenError<std::io::Error, BasicErrorResponse>,
    rejected: AuthError,
) -> AuthError {
    match error {
        RequestTokenError::ServerResponse(response) => match response.error() {
            BasicErrorResponseType::InvalidGrant => rejected,
            other => AuthError::Refused(other.as_ref().to_owned()),
        },
        RequestTokenError::Request(e) => AuthError::Network(e.to_string()),
        RequestTokenError::Parse(..) => AuthError::Refused("unexpected token response".into()),
        RequestTokenError::Other(message) => AuthError::Refused(message),
    }
}

/// The tokens to store, from a token reply and, on refresh, the previous ones.
fn tokens(
    reply: &TokenReply,
    previous: Option<&ChatgptTokens>,
) -> Result<ChatgptTokens, AuthError> {
    let access_token = reply.access_token().secret().clone();
    let id_claims = reply
        .extra_fields()
        .id_token
        .as_deref()
        .map(Claims::read)
        .unwrap_or_default();
    let claims = id_claims.or(Claims::read(&access_token));
    let refresh_token = reply
        .refresh_token()
        .map(|t| t.secret().clone())
        .or_else(|| previous.map(|p| p.refresh_token.clone()))
        .ok_or_else(|| AuthError::Refused("no refresh token in the reply".into()))?;
    let now = unix_now();
    let expires_at = reply
        .expires_in()
        .map(|lifetime| now.saturating_add(lifetime.as_secs()))
        .or(Claims::read(&access_token).expires_at)
        .unwrap_or(now + DEFAULT_LIFETIME_SECS);
    Ok(ChatgptTokens {
        access_token,
        refresh_token,
        expires_at,
        account_id: claims
            .account_id
            .or_else(|| previous.map(|p| p.account_id.clone()))
            .ok_or(AuthError::NoAccount)?,
        email: claims
            .email
            .or_else(|| previous.and_then(|p| p.email.clone())),
        plan: claims
            .plan
            .or_else(|| previous.and_then(|p| p.plan.clone())),
    })
}

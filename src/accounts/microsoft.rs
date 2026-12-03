use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DEVICE_CODE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBOX_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MINECRAFT_LOGIN_URL: &str =
    "https://api.minecraftservices.com/authentication/login_with_xbox";
const ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const KEYRING_SERVICE: &str = "cleopatra-launcher";
const USER_AGENT: &str = "CleopatraLauncher/0.1.0 (Minecraft Java launcher)";

fn allowed_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && matches!(
            url.host_str().unwrap_or_default(),
            "login.microsoftonline.com"
                | "user.auth.xboxlive.com"
                | "xsts.auth.xboxlive.com"
                | "api.minecraftservices.com"
        )
}

pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if allowed_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|error| format!("Create Microsoft HTTPS client: {error}"))
}

#[derive(Clone, Debug, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    #[serde(default)]
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub skin_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredTokens {
    pub client_id: String,
    pub refresh_token: String,
    pub access_token: String,
    /// Unix timestamp after which the Minecraft access token should be refreshed.
    pub expires_at: u64,
}

impl StoredTokens {
    pub fn is_fresh(&self) -> bool {
        self.expires_at > unix_now().saturating_add(120)
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

pub async fn request_device_code(client_id: &str) -> Result<DeviceCode, String> {
    let http = client()?;
    let response = http
        .post(DEVICE_CODE_URL)
        .form(&[
            ("client_id", client_id),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .map_err(|error| format!("Start Microsoft sign-in: {error}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read Microsoft sign-in response: {error}"))?;
    if !status.is_success() {
        return Err(format!(
            "Microsoft rejected the sign-in request ({status}). Check that the application ID is a registered public client with device-code flow enabled. {}",
            summarize_error(&body)
        ));
    }
    serde_json::from_str(&body)
        .map_err(|error| format!("Parse Microsoft device-code response: {error}"))
}

/// Wait for the user to finish signing in. `cancelled` is checked between
/// polls so closing the dialog does not leave an authentication task running.
pub async fn wait_for_tokens(
    client_id: &str,
    device_code: &DeviceCode,
    cancelled: impl Fn() -> bool,
) -> Result<StoredTokens, String> {
    let http = client()?;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(device_code.expires_in);
    let mut interval = device_code.interval.max(1);
    loop {
        if cancelled() {
            return Err("Microsoft sign-in was cancelled.".into());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("The Microsoft sign-in code expired. Start sign-in again.".into());
        }
        tokio::time::sleep(Duration::from_secs(interval)).await;
        let response = http
            .post(TOKEN_URL)
            .form(&[
                ("client_id", client_id),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", device_code.device_code.as_str()),
            ])
            .send()
            .await
            .map_err(|error| format!("Poll Microsoft sign-in: {error}"))?;
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|error| format!("Read Microsoft token response: {error}"))?;
        if status.is_success() {
            let token: Value = serde_json::from_str(&body)
                .map_err(|error| format!("Parse Microsoft token response: {error}"))?;
            let access = token["access_token"]
                .as_str()
                .ok_or("Microsoft response has no access token")?;
            let refresh = token["refresh_token"]
                .as_str()
                .ok_or("Microsoft response has no refresh token")?;
            return finish_sign_in(client_id, access, refresh).await;
        }
        let error = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|value| value["error"].as_str().map(str::to_owned))
            .unwrap_or_default();
        match error.as_str() {
            "authorization_pending" => continue,
            "slow_down" => {
                interval += 5;
                continue;
            }
            "authorization_declined" => {
                return Err("Microsoft sign-in was declined on the sign-in page.".into())
            }
            "expired_token" => {
                return Err("The Microsoft sign-in code expired. Start sign-in again.".into())
            }
            "bad_verification_code" => return Err("Microsoft rejected the sign-in code.".into()),
            _ => {
                return Err(format!(
                    "Microsoft sign-in failed. {}",
                    summarize_error(&body)
                ))
            }
        }
    }
}

use serde_json::Value;

async fn finish_sign_in(
    client_id: &str,
    microsoft_access_token: &str,
    refresh_token: &str,
) -> Result<StoredTokens, String> {
    let http = client()?;
    let (xsts_token, user_hash) = xbox_chain(&http, microsoft_access_token).await?;
    let minecraft = http
        .post(MINECRAFT_LOGIN_URL)
        .json(&serde_json::json!({
            "identityToken": format!("XBL3.0 x={user_hash};{xsts_token}")
        }))
        .send()
        .await
        .map_err(|error| format!("Authenticate with Minecraft services: {error}"))?;
    let status = minecraft.status();
    let body = minecraft
        .text()
        .await
        .map_err(|error| format!("Read Minecraft authentication response: {error}"))?;
    if !status.is_success() {
        return Err(format!(
            "Minecraft authentication failed ({status}). {}",
            summarize_error(&body)
        ));
    }
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("Parse Minecraft authentication response: {error}"))?;
    let access_token = value["access_token"]
        .as_str()
        .ok_or("Minecraft authentication response has no access token")?;
    let expires_in = value["expires_in"].as_u64().unwrap_or(86_400);
    let tokens = StoredTokens {
        client_id: client_id.to_owned(),
        refresh_token: refresh_token.to_owned(),
        access_token: access_token.to_owned(),
        expires_at: unix_now() + expires_in.saturating_sub(60),
    };
    verify_ownership_and_profile(&http, access_token).await?;
    Ok(tokens)
}

/// Fetch the owned Minecraft profile. A 404 here means the Microsoft account
/// has never created a Java profile; an empty entitlement store means it does
/// not own Java Edition.
pub async fn profile_for(access_token: &str) -> Result<Profile, String> {
    let http = client()?;
    verify_ownership_and_profile(&http, access_token).await
}

async fn verify_ownership_and_profile(
    http: &reqwest::Client,
    access_token: &str,
) -> Result<Profile, String> {
    let entitlements = http
        .get(ENTITLEMENTS_URL)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|error| format!("Check Minecraft ownership: {error}"))?;
    if entitlements.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err("Minecraft rejected the session token. Sign in again.".into());
    }
    if !entitlements.status().is_success() {
        return Err(format!(
            "Could not check Minecraft ownership ({}). Try again later.",
            entitlements.status()
        ));
    }
    let body = entitlements
        .text()
        .await
        .map_err(|error| format!("Read ownership response: {error}"))?;
    let value: Value = serde_json::from_str(&body).unwrap_or_default();
    if value["items"]
        .as_array()
        .is_none_or(|items| items.is_empty())
    {
        return Err(
            "This Microsoft account does not own Minecraft: Java Edition. The launcher does not bypass ownership checks."
                .into(),
        );
    }
    let profile = http
        .get(PROFILE_URL)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|error| format!("Fetch Minecraft profile: {error}"))?;
    let status = profile.status();
    let body = profile
        .text()
        .await
        .map_err(|error| format!("Read Minecraft profile: {error}"))?;
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(
            "This Microsoft account has no Minecraft: Java Edition profile. Open the official launcher once to create it."
                .into(),
        );
    }
    if !status.is_success() {
        return Err(format!(
            "Could not fetch the Minecraft profile ({status}). {}",
            summarize_error(&body)
        ));
    }
    let value: Value =
        serde_json::from_str(&body).map_err(|error| format!("Parse Minecraft profile: {error}"))?;
    let id = value["id"].as_str().ok_or("Profile has no id")?.to_owned();
    let name = value["name"]
        .as_str()
        .ok_or("Profile has no name")?
        .to_owned();
    let skin_url = value["skins"]
        .as_array()
        .and_then(|skins| skins.first())
        .and_then(|skin| skin["url"].as_str())
        .map(str::to_owned);
    Ok(Profile { id, name, skin_url })
}

async fn xbox_chain(
    http: &reqwest::Client,
    microsoft_access_token: &str,
) -> Result<(String, String), String> {
    let xbox = http
        .post(XBOX_AUTH_URL)
        .json(&serde_json::json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={microsoft_access_token}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }))
        .send()
        .await
        .map_err(|error| format!("Xbox Live authentication: {error}"))?;
    let status = xbox.status();
    let body = xbox
        .text()
        .await
        .map_err(|error| format!("Read Xbox Live response: {error}"))?;
    if !status.is_success() {
        return Err(format!(
            "Xbox Live authentication failed ({status}). {}",
            summarize_error(&body)
        ));
    }
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("Parse Xbox Live response: {error}"))?;
    let token = value["Token"]
        .as_str()
        .ok_or("Xbox Live response has no token")?
        .to_owned();

    let xsts = http
        .post(XSTS_URL)
        .json(&serde_json::json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [token]
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }))
        .send()
        .await
        .map_err(|error| format!("Xbox security token request: {error}"))?;
    let status = xsts.status();
    let body = xsts
        .text()
        .await
        .map_err(|error| format!("Read XSTS response: {error}"))?;
    let value: Value = serde_json::from_str(&body).unwrap_or_default();
    if !status.is_success() {
        let code = value["XErr"].as_u64().unwrap_or_default();
        return Err(match code {
            2_148_916_233 => "This Microsoft account has no Xbox profile. Create one at xbox.com, then try again.".into(),
            2_148_916_235 => "Xbox Live is not available in this account's country or region.".into(),
            2_148_916_236 | 2_148_916_237 => "This Microsoft account needs adult verification before it can play online.".into(),
            2_148_916_238 => "This is a child account. An adult in the Microsoft family group must grant permission.".into(),
            _ => format!("Xbox security token request failed ({status}). {}", summarize_error(&body)),
        });
    }
    let xsts_token = value["Token"]
        .as_str()
        .ok_or("XSTS response has no token")?;
    let user_hash = value["DisplayClaims"]["xui"]
        .as_array()
        .and_then(|claims| claims.first())
        .and_then(|claim| claim["uhs"].as_str())
        .ok_or("XSTS response has no user hash")?;
    Ok((xsts_token.to_owned(), user_hash.to_owned()))
}

pub async fn refresh_tokens(client_id: &str, refresh_token: &str) -> Result<StoredTokens, String> {
    let http = client()?;
    let response = http
        .post(TOKEN_URL)
        .form(&[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .map_err(|error| format!("Refresh Microsoft session: {error}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read Microsoft refresh response: {error}"))?;
    if !status.is_success() {
        return Err(format!(
            "Microsoft session expired. Sign in again. {}",
            summarize_error(&body)
        ));
    }
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("Parse Microsoft refresh response: {error}"))?;
    let access = value["access_token"]
        .as_str()
        .ok_or("No Microsoft access token")?;
    let refresh = value["refresh_token"].as_str().unwrap_or(refresh_token);
    finish_sign_in(client_id, access, refresh).await
}

pub fn save_tokens(account_id: &str, tokens: &StoredTokens) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, account_id)
        .map_err(|error| format!("Open the OS credential store: {error}"))?;
    let json = serde_json::to_string(tokens)
        .map_err(|error| format!("Serialize account tokens: {error}"))?;
    entry
        .set_password(&json)
        .map_err(|error| format!("Save account tokens in the OS credential store: {error}"))
}

pub fn load_tokens(account_id: &str) -> Result<StoredTokens, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, account_id)
        .map_err(|error| format!("Open the OS credential store: {error}"))?;
    let json = entry
        .get_password()
        .map_err(|error| format!("Read account tokens from the OS credential store: {error}"))?;
    serde_json::from_str(&json).map_err(|error| format!("Parse stored account tokens: {error}"))
}

pub fn delete_tokens(account_id: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, account_id)
        .map_err(|error| format!("Open the OS credential store: {error}"))?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!(
            "Remove account tokens from the OS credential store: {error}"
        )),
    }
}

fn summarize_error(body: &str) -> String {
    let value: Value = serde_json::from_str(body).unwrap_or_default();
    for key in ["error_description", "error", "Message", "message"] {
        if let Some(message) = value[key].as_str() {
            return message.to_owned();
        }
    }
    if body.trim().is_empty() {
        String::new()
    } else {
        body.chars().take(300).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_official_authentication_hosts_are_allowed() {
        assert!(allowed_host(
            &reqwest::Url::parse("https://api.minecraftservices.com/minecraft/profile")
                .expect("url")
        ));
        assert!(allowed_host(
            &reqwest::Url::parse("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
                .expect("url")
        ));
        assert!(!allowed_host(
            &reqwest::Url::parse("https://example.com/token").expect("url")
        ));
        assert!(!allowed_host(
            &reqwest::Url::parse("http://api.minecraftservices.com/profile").expect("url")
        ));
    }

    #[test]
    fn token_freshness_respects_the_expiry_margin() {
        let mut tokens = StoredTokens {
            client_id: "id".into(),
            refresh_token: "refresh".into(),
            access_token: "access".into(),
            expires_at: unix_now() + 300,
        };
        assert!(tokens.is_fresh());
        tokens.expires_at = unix_now() + 60;
        assert!(!tokens.is_fresh());
    }
}

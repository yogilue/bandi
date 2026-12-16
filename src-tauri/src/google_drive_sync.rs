//! Google 雲端硬碟同步通道（繁體中文 fork 新增，上游沒有這個檔案）。
//!
//! 做法：使用者自備 Google Cloud 的「電腦版應用程式」OAuth 用戶端，用系統瀏覽器
//! ＋本機回呼（127.0.0.1 隨機連接埠）＋PKCE 完成 Google 登入，只要求
//! `drive.appdata` 權限，把端對端加密後的備份檔放進雲端硬碟的應用程式專屬
//! 隱藏資料夾（appDataFolder）。這個資料夾只有同一個 OAuth 用戶端讀得到，
//! 所以每台電腦都要填同一組用戶端 ID。
//!
//! 為了不改動上游的設定結構（方便日後跟進上游更新），沿用既有欄位：
//!   username         = OAuth 用戶端 ID（Client ID）
//!   password         = OAuth 用戶端密鑰（Client secret）
//!   auth_token       = Google refresh token（登入成功後寫入）
//!   auth_header_name = 已登入的 Google 帳號（只用來顯示）
//!   filename         = 備份檔名
//!
//! 給使用者看的訊息維持簡體原文，由前端 i18n 轉成繁體或英文。

use crate::sync_bundle::{CloudSyncRequestConfig, CloudSyncTestResult};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleDriveLoginResult {
  pub refresh_token: String,
  pub account: String,
}

#[cfg(mobile)]
const MOBILE_UNSUPPORTED: &str = "Google 云端硬盘同步目前仅支持桌面版";

fn normalize_filename(raw: Option<&str>) -> Result<String, String> {
  let name = crate::sync_bundle::normalize_cloud_filename(raw);
  if name.chars().count() > 128 || name.chars().any(char::is_control) {
    return Err("同步文件名无效（最多 128 个字符，且不能包含控制字符）".to_string());
  }
  Ok(name)
}

const BUILTIN_CLIENT_ID: Option<&str> = option_env!("MAAM_GOOGLE_CLIENT_ID");
const BUILTIN_CLIENT_SECRET: Option<&str> = option_env!("MAAM_GOOGLE_CLIENT_SECRET");

#[cfg(test)]
thread_local! {
  static BUILTIN_CLIENT_OVERRIDE: std::cell::Cell<Option<Option<(&'static str, &'static str)>>> =
    std::cell::Cell::new(None);
}

#[cfg(test)]
fn set_builtin_client_override_for_test(value: Option<Option<(&'static str, &'static str)>>) {
  BUILTIN_CLIENT_OVERRIDE.with(|cell| cell.set(value));
}

fn validate_client_id(raw: &str) -> Result<&str, String> {
  let client_id = raw.trim();
  if client_id.is_empty() {
    return Err("请填写有效的 Google OAuth 客户端 ID".to_string());
  }
  const SUFFIX: &str = ".apps.googleusercontent.com";
  let malformed = || {
    "这不是完整的 Google OAuth 客户端 ID。完整的 ID 以数字开头、以 .apps.googleusercontent.com 结尾，请从 Google Cloud 控制台复制，或直接粘贴下载的 JSON 内容".to_string()
  };
  if client_id.len() > 256 || !client_id.is_ascii() {
    return Err(malformed());
  }
  let Some(prefix) = client_id.strip_suffix(SUFFIX) else {
    return Err(malformed());
  };
  if prefix.is_empty()
    || !prefix.as_bytes()[0].is_ascii_digit()
    || !prefix
      .bytes()
      .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
  {
    return Err(malformed());
  }
  Ok(client_id)
}

fn builtin_client_from(id: Option<&'static str>, secret: Option<&'static str>) -> Option<(&'static str, &'static str)> {
  let id = id?.trim();
  let secret = secret?.trim();
  if secret.is_empty() || secret.chars().any(|c| c.is_whitespace() || c.is_control()) {
    return None;
  }
  let id = validate_client_id(id).ok()?;
  Some((id, secret))
}

fn builtin_client() -> Option<(&'static str, &'static str)> {
  #[cfg(test)]
  if let Some(value) = BUILTIN_CLIENT_OVERRIDE.with(|cell| cell.get()) {
    return value;
  }
  builtin_client_from(BUILTIN_CLIENT_ID, BUILTIN_CLIENT_SECRET)
}

pub fn has_builtin_client() -> bool {
  cfg!(desktop) && builtin_client().is_some()
}

fn resolve_client<'a>(username: &'a str, password: &'a str) -> Result<(&'a str, &'a str), String> {
  if !username.trim().is_empty() {
    let client_id = validate_client_id(username)?;
    return Ok((client_id, password.trim()));
  }
  if let Some((id, secret)) = builtin_client() {
    return Ok((id, secret));
  }
  Err("此版本没有内置 Google 登录，请先填写自己的 OAuth 客户端 ID".to_string())
}

pub fn validate_config(cfg: &CloudSyncRequestConfig) -> Result<(), String> {
  let _ = resolve_client(&cfg.username, &cfg.password)?;
  let token = cfg.auth_token.trim();
  if token.is_empty() || token.chars().any(char::is_control) {
    return Err("请先点击「使用 Google 登录」完成授权".to_string());
  }
  let _ = normalize_filename(cfg.filename.as_deref())?;
  Ok(())
}

pub async fn test_connection(cfg: &CloudSyncRequestConfig) -> Result<CloudSyncTestResult, String> {
  #[cfg(desktop)]
  {
    imp::test_connection(&imp::Endpoints::google(), cfg).await
  }
  #[cfg(mobile)]
  {
    let _ = cfg;
    Err(MOBILE_UNSUPPORTED.to_string())
  }
}

pub async fn upload_bundle(
  cfg: &CloudSyncRequestConfig,
  encrypted_json: String,
) -> Result<String, String> {
  #[cfg(desktop)]
  {
    imp::upload_bundle(&imp::Endpoints::google(), cfg, encrypted_json).await
  }
  #[cfg(mobile)]
  {
    let _ = (cfg, encrypted_json);
    Err(MOBILE_UNSUPPORTED.to_string())
  }
}

pub async fn download_bundle(cfg: &CloudSyncRequestConfig) -> Result<String, String> {
  #[cfg(desktop)]
  {
    imp::download_bundle(&imp::Endpoints::google(), cfg).await
  }
  #[cfg(mobile)]
  {
    let _ = cfg;
    Err(MOBILE_UNSUPPORTED.to_string())
  }
}

pub async fn start_login(
  client_id: &str,
  client_secret: &str,
  language: Option<&str>,
) -> Result<GoogleDriveLoginResult, String> {
  #[cfg(desktop)]
  {
    let (client_id, client_secret) = resolve_client(client_id, client_secret)?;
    imp::login(
      &imp::Endpoints::google(),
      client_id,
      client_secret,
      language,
      crate::platform::open_external_browser,
    )
    .await
  }
  #[cfg(mobile)]
  {
    let _ = (client_id, client_secret, language);
    Err(MOBILE_UNSUPPORTED.to_string())
  }
}

pub fn cancel_login() {
  #[cfg(desktop)]
  imp::cancel_login();
}

#[cfg(desktop)]
mod imp {
  use super::{normalize_filename, resolve_client, validate_client_id, validate_config, GoogleDriveLoginResult};
  use crate::sync_bundle::{CloudSyncRequestConfig, CloudSyncTestResult, MAX_SYNC_BODY_BYTES};
  use base64::Engine;
  use rand::RngCore;
  use serde::Deserialize;
  use sha2::{Digest, Sha256};
  use std::collections::HashMap;
  use std::sync::{Mutex, OnceLock};
  use std::time::{Duration, Instant};
  use tokio::io::{AsyncReadExt, AsyncWriteExt};

  const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata";
  const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
  const TOKEN_REUSE_MARGIN: Duration = Duration::from_secs(60);
  const BUNDLE_MIME: &str = "application/octet-stream";

  /// 各服務的網址集中在這裡，單元測試會換成本機的模擬伺服器。
  #[derive(Debug, Clone)]
  pub(super) struct Endpoints {
    pub auth: String,
    pub token: String,
    pub api: String,
    pub upload: String,
  }

  impl Endpoints {
    pub(super) fn google() -> Self {
      Self {
        auth: "https://accounts.google.com/o/oauth2/v2/auth".to_string(),
        token: "https://oauth2.googleapis.com/token".to_string(),
        api: "https://www.googleapis.com/drive/v3".to_string(),
        upload: "https://www.googleapis.com/upload/drive/v3".to_string(),
      }
    }
  }

  struct HttpReply {
    status: u16,
    location: Option<String>,
    body: String,
  }

  async fn http_send(
    method: &str,
    url: &str,
    headers: Vec<(&'static str, String)>,
    body: Option<Vec<u8>>,
  ) -> Result<HttpReply, String> {
    let client = crate::platform::new_reqwest_client_builder()
      .user_agent("MultiAgentAccountManager/0.5")
      .redirect(reqwest::redirect::Policy::limited(5))
      .connect_timeout(Duration::from_secs(15))
      .timeout(Duration::from_secs(120))
      .build()
      .map_err(|e| format!("初始化 Google 云端硬盘请求失败: {e}"))?;
    let http_method = reqwest::Method::from_bytes(method.as_bytes())
      .map_err(|_| "不支持的 HTTP 方法".to_string())?;
    let mut req = client.request(http_method, url);
    for (k, v) in headers {
      req = req.header(k, v);
    }
    if let Some(payload) = body {
      req = req.body(payload);
    }
    let resp = req
      .send()
      .await
      .map_err(|e| format!("连接 Google 服务失败: {}", e.without_url()))?;
    let status = resp.status().as_u16();
    let location = resp
      .headers()
      .get(reqwest::header::LOCATION)
      .and_then(|v| v.to_str().ok())
      .map(str::to_string);
    if resp
      .content_length()
      .is_some_and(|n| n > (MAX_SYNC_BODY_BYTES as u64) + 65_536)
    {
      return Err("Google 云端硬盘备份体积超出限制".to_string());
    }
    let body = resp
      .text()
      .await
      .map_err(|e| format!("读取 Google 服务响应失败: {}", e.without_url()))?;
    Ok(HttpReply {
      status,
      location,
      body,
    })
  }

  fn clip(text: &str, max_chars: usize) -> String {
    let clean: String = text
      .chars()
      .map(|c| if c.is_control() { ' ' } else { c })
      .collect();
    let clean = clean.trim();
    if clean.chars().count() <= max_chars {
      clean.to_string()
    } else {
      let cut: String = clean.chars().take(max_chars).collect();
      format!("{cut}…")
    }
  }

  // ---------------------------------------------------------------------------------------------
  // OAuth 權杖
  // ---------------------------------------------------------------------------------------------

  #[derive(Debug, Deserialize)]
  struct TokenResponse {
    #[serde(default)]
    access_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    refresh_token: Option<String>,
  }

  fn token_error(status: u16, body: &str, during_login: bool) -> String {
    let parsed: serde_json::Value = serde_json::from_str(body).unwrap_or(serde_json::Value::Null);
    let code = parsed["error"].as_str().unwrap_or("");
    let desc = parsed["error_description"].as_str().unwrap_or("");
    match code {
      "invalid_grant" if during_login => {
        "Google 授权码无效或已过期，请重新点击「使用 Google 登录」".to_string()
      }
      "invalid_grant" => "Google 登录已过期或已被撤销，请重新点击「使用 Google 登录」".to_string(),
      "invalid_client" | "unauthorized_client" => {
        "OAuth 客户端 ID 或客户端密钥不正确，请对照 Google Cloud 控制台重新填写".to_string()
      }
      "invalid_request" if desc.contains("client_secret") => {
        "缺少客户端密钥，请填写 Google Cloud 控制台提供的 Client secret".to_string()
      }
      _ => {
        let detail = if desc.is_empty() { code } else { desc };
        if detail.is_empty() {
          format!("Google 授权请求失败（HTTP {status}）")
        } else {
          format!("Google 授权请求失败（HTTP {status}）：{}", clip(detail, 160))
        }
      }
    }
  }

  async fn request_token(
    ep: &Endpoints,
    form: &[(&str, &str)],
    during_login: bool,
  ) -> Result<TokenResponse, String> {
    let form_body = {
      let mut encoder = url::form_urlencoded::Serializer::new(String::new());
      for (k, v) in form {
        if !v.is_empty() {
          encoder.append_pair(k, v);
        }
      }
      encoder.finish()
    };
    let reply = http_send(
      "POST",
      &ep.token,
      vec![(
        "Content-Type",
        "application/x-www-form-urlencoded".to_string(),
      )],
      Some(form_body.into_bytes()),
    )
    .await?;
    if !(200..300).contains(&reply.status) {
      return Err(token_error(reply.status, &reply.body, during_login));
    }
    serde_json::from_str::<TokenResponse>(&reply.body)
      .map_err(|_| "解析 Google 授权响应失败".to_string())
  }

  struct CachedToken {
    access_token: String,
    expires_at: Instant,
  }

  /// 存取權杖只放在記憶體裡（一小時左右就過期），不寫入設定檔。
  fn token_cache() -> &'static Mutex<HashMap<String, CachedToken>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CachedToken>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
  }

  fn cache_key(ep: &Endpoints, client_id: &str, refresh_token: &str) -> String {
    format!("{}\n{client_id}\n{refresh_token}", ep.token)
  }

  fn store_access_token(key: String, access_token: &str, expires_in: Option<u64>) {
    let ttl = Duration::from_secs(expires_in.unwrap_or(3600).clamp(60, 86_400));
    if let Ok(mut cache) = token_cache().lock() {
      let now = Instant::now();
      cache.retain(|_, entry| entry.expires_at > now);
      if cache.len() >= 8 {
        cache.clear();
      }
      cache.insert(
        key,
        CachedToken {
          access_token: access_token.to_string(),
          expires_at: now + ttl,
        },
      );
    }
  }

  async fn access_token(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
    force_refresh: bool,
  ) -> Result<String, String> {
    validate_config(cfg)?;
    let (client_id, client_secret) = resolve_client(&cfg.username, &cfg.password)?;
    let refresh_token = cfg.auth_token.trim();
    let key = cache_key(ep, client_id, refresh_token);
    if !force_refresh {
      if let Ok(cache) = token_cache().lock() {
        if let Some(cached) = cache.get(&key) {
          if cached.expires_at > Instant::now() + TOKEN_REUSE_MARGIN {
            return Ok(cached.access_token.clone());
          }
        }
      }
    }
    let resp = request_token(
      ep,
      &[
        ("client_id", client_id),
        ("client_secret", client_secret),
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
      ],
      false,
    )
    .await?;
    let token = resp
      .access_token
      .filter(|t| !t.is_empty())
      .ok_or_else(|| "Google 未返回授权凭证，请重新点击「使用 Google 登录」".to_string())?;
    store_access_token(key, &token, resp.expires_in);
    Ok(token)
  }

  // ---------------------------------------------------------------------------------------------
  // Drive API
  // ---------------------------------------------------------------------------------------------

  fn drive_error(status: u16, body: &str) -> String {
    let parsed: serde_json::Value = serde_json::from_str(body).unwrap_or(serde_json::Value::Null);
    let err = &parsed["error"];
    let message = err["message"].as_str().unwrap_or("");
    let mut reasons: Vec<&str> = Vec::new();
    if let Some(list) = err["errors"].as_array() {
      reasons.extend(list.iter().filter_map(|item| item["reason"].as_str()));
    }
    if let Some(list) = err["details"].as_array() {
      reasons.extend(list.iter().filter_map(|item| item["reason"].as_str()));
    }
    let has = |needle: &str| reasons.iter().any(|r| r.eq_ignore_ascii_case(needle));
    if status == 401 {
      return "Google 登录已失效，请重新点击「使用 Google 登录」".to_string();
    }
    if has("accessNotConfigured")
      || has("SERVICE_DISABLED")
      || message.contains("has not been used in project")
      || message.contains("it is disabled")
    {
      return "此 Google Cloud 项目尚未启用 Google Drive API，请先到 Google Cloud 控制台启用后再试"
        .to_string();
    }
    if has("insufficientPermissions")
      || has("ACCESS_TOKEN_SCOPE_INSUFFICIENT")
      || message.contains("insufficient authentication scopes")
    {
      return "Google 授权范围不足，请重新点击「使用 Google 登录」并同意云端硬盘应用数据权限"
        .to_string();
    }
    if has("storageQuotaExceeded") {
      return "Google 云端硬盘空间不足，无法上传备份".to_string();
    }
    if status == 429 || has("rateLimitExceeded") || has("userRateLimitExceeded") {
      return "Google 云端硬盘请求过于频繁，请稍后再试".to_string();
    }
    if (500..600).contains(&status) {
      return format!("Google 云端硬盘服务暂时异常（HTTP {status}），请稍后再试");
    }
    if message.is_empty() {
      format!("Google 云端硬盘请求失败（HTTP {status}）")
    } else {
      format!(
        "Google 云端硬盘请求失败（HTTP {status}）：{}",
        clip(message, 160)
      )
    }
  }

  /// 帶著存取權杖呼叫 Drive；權杖被判定失效（401）時重新換一次再試。
  async fn drive_send(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
    method: &str,
    url: &str,
    headers: Vec<(&'static str, String)>,
    body: Option<Vec<u8>>,
  ) -> Result<HttpReply, String> {
    let mut force_refresh = false;
    loop {
      let token = access_token(ep, cfg, force_refresh).await?;
      let mut all_headers = headers.clone();
      all_headers.push(("Authorization", format!("Bearer {token}")));
      let reply = http_send(method, url, all_headers, body.clone()).await?;
      if reply.status == 401 && !force_refresh {
        force_refresh = true;
        continue;
      }
      return Ok(reply);
    }
  }

  #[derive(Debug, Deserialize)]
  struct DriveFile {
    id: String,
    #[serde(default)]
    size: Option<String>,
  }

  #[derive(Debug, Deserialize)]
  struct DriveFileList {
    #[serde(default)]
    files: Vec<DriveFile>,
  }

  fn drive_query_literal(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
  }

  /// 依檔名在 appDataFolder 找備份檔；同名有多個時取最近修改的那一個。
  async fn find_backup_file(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
    filename: &str,
  ) -> Result<Option<DriveFile>, String> {
    let query = format!("name = '{}'", drive_query_literal(filename));
    let url = url::Url::parse_with_params(
      &format!("{}/files", ep.api),
      &[
        ("spaces", "appDataFolder"),
        ("q", query.as_str()),
        ("orderBy", "modifiedTime desc"),
        ("pageSize", "10"),
        ("fields", "files(id,name,size,modifiedTime)"),
      ],
    )
    .map_err(|_| "Google 云端硬盘地址无效".to_string())?;
    let reply = drive_send(ep, cfg, "GET", url.as_str(), Vec::new(), None).await?;
    if !(200..300).contains(&reply.status) {
      return Err(drive_error(reply.status, &reply.body));
    }
    let list: DriveFileList = serde_json::from_str(&reply.body)
      .map_err(|_| "解析 Google 云端硬盘文件列表失败".to_string())?;
    Ok(list.files.into_iter().next())
  }

  async fn fetch_account_label(ep: &Endpoints, cfg: &CloudSyncRequestConfig) -> Result<String, String> {
    let url = url::Url::parse_with_params(
      &format!("{}/about", ep.api),
      &[("fields", "user(displayName,emailAddress)")],
    )
    .map_err(|_| "Google 云端硬盘地址无效".to_string())?;
    let reply = drive_send(ep, cfg, "GET", url.as_str(), Vec::new(), None).await?;
    if !(200..300).contains(&reply.status) {
      return Err(drive_error(reply.status, &reply.body));
    }
    let parsed: serde_json::Value =
      serde_json::from_str(&reply.body).unwrap_or(serde_json::Value::Null);
    let user = &parsed["user"];
    let label = user["emailAddress"]
      .as_str()
      .filter(|s| !s.trim().is_empty())
      .or_else(|| user["displayName"].as_str())
      .unwrap_or("");
    Ok(clip(label, 120))
  }

  fn remote_label(filename: &str) -> String {
    format!("Google Drive appDataFolder/{filename}")
  }

  pub(super) async fn test_connection(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
  ) -> Result<CloudSyncTestResult, String> {
    validate_config(cfg)?;
    let filename = normalize_filename(cfg.filename.as_deref())?;
    let account = fetch_account_label(ep, cfg).await?;
    let file_exists = find_backup_file(ep, cfg, &filename).await?.is_some();
    let who = if account.is_empty() {
      String::new()
    } else {
      format!("（{account}）")
    };
    let message = if file_exists {
      format!("Google 云端硬盘连接成功{who}，已检测到云端加密备份")
    } else {
      format!("Google 云端硬盘连接成功{who}，云端尚无备份，可点击上传创建")
    };
    Ok(CloudSyncTestResult {
      ok: true,
      remote_url: remote_label(&filename),
      file_exists,
      resolved_gist_id: None,
      message,
    })
  }

  /// 用「可續傳上傳」寫入內容：先開上傳工作階段拿到工作階段網址，再把整份內容送過去。
  /// 備份可能超過簡易上傳建議的 5 MB，所以一律走這條路。
  pub(super) async fn upload_bundle(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
    encrypted_json: String,
  ) -> Result<String, String> {
    validate_config(cfg)?;
    let filename = normalize_filename(cfg.filename.as_deref())?;
    if encrypted_json.len() > MAX_SYNC_BODY_BYTES {
      return Err("Google 云端硬盘备份体积超出限制".to_string());
    }
    let existing = find_backup_file(ep, cfg, &filename).await?;
    let (method, start_url, metadata) = match existing {
      Some(file) => (
        "PATCH",
        format!(
          "{}/files/{}?uploadType=resumable",
          ep.upload,
          safe_file_id(&file.id)?
        ),
        serde_json::json!({}),
      ),
      None => (
        "POST",
        format!("{}/files?uploadType=resumable", ep.upload),
        serde_json::json!({
          "name": filename,
          "parents": ["appDataFolder"],
          "mimeType": BUNDLE_MIME,
        }),
      ),
    };
    let start = drive_send(
      ep,
      cfg,
      method,
      &start_url,
      vec![
        ("Content-Type", "application/json; charset=UTF-8".to_string()),
        ("X-Upload-Content-Type", BUNDLE_MIME.to_string()),
        ("X-Upload-Content-Length", encrypted_json.len().to_string()),
      ],
      Some(metadata.to_string().into_bytes()),
    )
    .await?;
    if !(200..300).contains(&start.status) {
      return Err(drive_error(start.status, &start.body));
    }
    let session_url = start
      .location
      .filter(|u| is_trusted_session_url(ep, u))
      .ok_or_else(|| "Google 云端硬盘未返回可用的上传地址".to_string())?;
    let done = drive_send(
      ep,
      cfg,
      "PUT",
      &session_url,
      vec![("Content-Type", BUNDLE_MIME.to_string())],
      Some(encrypted_json.into_bytes()),
    )
    .await?;
    if !(200..300).contains(&done.status) {
      return Err(drive_error(done.status, &done.body));
    }
    Ok(remote_label(&filename))
  }

  pub(super) async fn download_bundle(
    ep: &Endpoints,
    cfg: &CloudSyncRequestConfig,
  ) -> Result<String, String> {
    validate_config(cfg)?;
    let filename = normalize_filename(cfg.filename.as_deref())?;
    let file = find_backup_file(ep, cfg, &filename)
      .await?
      .ok_or_else(|| {
        "Google 云端硬盘尚无备份文件，请先在源设备点击「加密上传到云端」".to_string()
      })?;
    if file
      .size
      .as_deref()
      .and_then(|s| s.parse::<u64>().ok())
      .is_some_and(|n| n > MAX_SYNC_BODY_BYTES as u64)
    {
      return Err("Google 云端硬盘备份体积超出限制".to_string());
    }
    let url = format!("{}/files/{}?alt=media", ep.api, safe_file_id(&file.id)?);
    let reply = drive_send(ep, cfg, "GET", &url, Vec::new(), None).await?;
    if !(200..300).contains(&reply.status) {
      return Err(drive_error(reply.status, &reply.body));
    }
    let text = reply.body.trim();
    if text.is_empty() {
      return Err("Google 云端硬盘尚无备份内容，请先在源设备点击「加密上传到云端」".to_string());
    }
    if text.len() > MAX_SYNC_BODY_BYTES {
      return Err("Google 云端硬盘备份体积超出限制".to_string());
    }
    Ok(text.to_string())
  }

  /// Drive 的檔案 ID 只會有英數字、底線和連字號；其他內容一律不放進網址。
  fn safe_file_id(raw: &str) -> Result<&str, String> {
    let id = raw.trim();
    if id.is_empty()
      || id.len() > 256
      || !id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
      return Err("Google 云端硬盘返回的文件 ID 无效".to_string());
    }
    Ok(id)
  }

  /// 上傳工作階段網址必須是 HTTPS 的 Google 網域，或與上傳端點同源（單元測試的本機伺服器）。
  fn is_trusted_session_url(ep: &Endpoints, session_url: &str) -> bool {
    let Ok(target) = url::Url::parse(session_url) else {
      return false;
    };
    if let Ok(base) = url::Url::parse(&ep.upload) {
      if base.origin() == target.origin() {
        return true;
      }
    }
    target.scheme() == "https"
      && target.host_str().is_some_and(|host| {
        host == "googleapis.com"
          || host.ends_with(".googleapis.com")
          || host.ends_with(".google.com")
      })
  }

  // ---------------------------------------------------------------------------------------------
  // 登入（系統瀏覽器 + 本機回呼 + PKCE）
  // ---------------------------------------------------------------------------------------------

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  enum PageLang {
    Simplified,
    Traditional,
    English,
  }

  impl PageLang {
    fn from_code(code: Option<&str>) -> Self {
      match code.map(str::trim) {
        Some("zh-TW") => Self::Traditional,
        Some("en") => Self::English,
        _ => Self::Simplified,
      }
    }
  }

  fn callback_page(lang: PageLang, ok: bool) -> String {
    let (app, heading, hint) = match (lang, ok) {
      (PageLang::Traditional, true) => (
        "班底",
        "Google 授權已完成",
        "請回到「班底」繼續操作，這個頁面可以關閉了。",
      ),
      (PageLang::Traditional, false) => (
        "班底",
        "Google 授權沒有完成",
        "請回到「班底」重新按一次「使用 Google 登入」。",
      ),
      (PageLang::English, true) => (
        "Diehao",
        "Google authorization complete",
        "Return to Diehao to continue. You can close this page.",
      ),
      (PageLang::English, false) => (
        "Diehao",
        "Google authorization was not completed",
        "Return to Diehao and choose \"Sign in with Google\" again.",
      ),
      (PageLang::Simplified, true) => (
        "叠号",
        "Google 授权已完成",
        "请回到「叠号」继续操作，可以关闭此页面。",
      ),
      (PageLang::Simplified, false) => (
        "叠号",
        "Google 授权未完成",
        "请回到「叠号」重新点击「使用 Google 登录」。",
      ),
    };
    format!(
      "<!doctype html><html><head><meta charset=\"utf-8\"><title>{app}</title></head><body style=\"font-family:-apple-system,BlinkMacSystemFont,'Segoe UI','PingFang TC','Microsoft JhengHei',sans-serif;text-align:center;padding:64px 20px;color:#111\"><h3>{heading}</h3><p style=\"color:#666\">{hint}</p></body></html>"
    )
  }

  async fn respond(socket: &mut tokio::net::TcpStream, status_line: &str, html: &str) {
    let resp = format!(
      "HTTP/1.1 {status_line}\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
      html.len()
    );
    let _ = socket.write_all(resp.as_bytes()).await;
    let _ = socket.shutdown().await;
  }

  async fn read_request_head(socket: &mut tokio::net::TcpStream) -> Option<String> {
    let mut raw: Vec<u8> = Vec::with_capacity(2048);
    let mut buf = [0u8; 2048];
    loop {
      let n = tokio::time::timeout(Duration::from_secs(10), socket.read(&mut buf))
        .await
        .ok()?
        .ok()?;
      if n == 0 {
        break;
      }
      raw.extend_from_slice(&buf[..n]);
      if raw.windows(4).any(|w| w == b"\r\n\r\n") || raw.len() > 16 * 1024 {
        break;
      }
    }
    if raw.is_empty() {
      None
    } else {
      Some(String::from_utf8_lossy(&raw).into_owned())
    }
  }

  /// 回傳 None 表示這個連線跟授權結果無關（例如瀏覽器要 favicon），繼續等下一個。
  async fn handle_callback_connection(
    mut socket: tokio::net::TcpStream,
    expected_state: &str,
    lang: PageLang,
  ) -> Option<Result<String, String>> {
    let head = read_request_head(&mut socket).await?;
    let request_line = head.lines().next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    if method != "GET" {
      respond(&mut socket, "405 Method Not Allowed", "").await;
      return None;
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != "/" {
      respond(&mut socket, "404 Not Found", "").await;
      return None;
    }
    let params: HashMap<String, String> = url::form_urlencoded::parse(query.as_bytes())
      .into_owned()
      .collect();
    if params.get("state").map(String::as_str) != Some(expected_state) {
      respond(&mut socket, "400 Bad Request", &callback_page(lang, false)).await;
      return None;
    }
    if let Some(err) = params.get("error").filter(|e| !e.is_empty()) {
      respond(&mut socket, "200 OK", &callback_page(lang, false)).await;
      return Some(Err(if err == "access_denied" {
        "已取消 Google 授权".to_string()
      } else {
        format!("Google 授权失败：{}", clip(err, 80))
      }));
    }
    match params.get("code").filter(|c| !c.is_empty()) {
      Some(code) => {
        respond(&mut socket, "200 OK", &callback_page(lang, true)).await;
        Some(Ok(code.clone()))
      }
      None => {
        respond(&mut socket, "400 Bad Request", &callback_page(lang, false)).await;
        None
      }
    }
  }

  async fn wait_for_authorization_code(
    listener: tokio::net::TcpListener,
    expected_state: String,
    lang: PageLang,
  ) -> Result<String, String> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Result<String, String>>(4);
    loop {
      tokio::select! {
        accepted = listener.accept() => {
          match accepted {
            Ok((socket, _)) => {
              let tx = tx.clone();
              let state = expected_state.clone();
              tokio::spawn(async move {
                if let Some(outcome) = handle_callback_connection(socket, &state, lang).await {
                  let _ = tx.send(outcome).await;
                }
              });
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
          }
        }
        Some(outcome) = rx.recv() => return outcome,
      }
    }
  }

  fn random_urlsafe(bytes: usize) -> String {
    let mut raw = vec![0u8; bytes];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw)
  }

  fn pkce_challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
  }

  fn build_authorize_url(
    ep: &Endpoints,
    client_id: &str,
    redirect_uri: &str,
    code_challenge: &str,
    state: &str,
  ) -> Result<String, String> {
    let mut url =
      url::Url::parse(&ep.auth).map_err(|_| "Google 登录地址无效".to_string())?;
    url
      .query_pairs_mut()
      .append_pair("client_id", client_id)
      .append_pair("redirect_uri", redirect_uri)
      .append_pair("response_type", "code")
      .append_pair("scope", SCOPE)
      .append_pair("code_challenge", code_challenge)
      .append_pair("code_challenge_method", "S256")
      .append_pair("state", state)
      .append_pair("access_type", "offline")
      .append_pair("prompt", "consent");
    Ok(url.to_string())
  }

  fn login_cancel_slot() -> &'static Mutex<Option<tokio::sync::oneshot::Sender<()>>> {
    static SLOT: OnceLock<Mutex<Option<tokio::sync::oneshot::Sender<()>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
  }

  pub(super) fn cancel_login() {
    let pending = login_cancel_slot().lock().ok().and_then(|mut slot| slot.take());
    if let Some(tx) = pending {
      let _ = tx.send(());
    }
  }

  pub(super) async fn login<F>(
    ep: &Endpoints,
    client_id: &str,
    client_secret: &str,
    language: Option<&str>,
    open_browser: F,
  ) -> Result<GoogleDriveLoginResult, String>
  where
    F: FnOnce(&str) -> Result<(), String>,
  {
    let client_id = validate_client_id(client_id)?;
    let client_secret = client_secret.trim();
    let lang = PageLang::from_code(language);

    // 新的登入會取代還在等待中的上一次登入。
    let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel::<()>();
    if let Ok(mut slot) = login_cancel_slot().lock() {
      *slot = Some(cancel_tx);
    }

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
      .await
      .map_err(|e| format!("启动 Google 登录本地回调服务失败: {e}"))?;
    let port = listener
      .local_addr()
      .map_err(|e| format!("读取 Google 登录本地回调端口失败: {e}"))?
      .port();
    let redirect_uri = format!("http://127.0.0.1:{port}");
    let code_verifier = random_urlsafe(48);
    let state = random_urlsafe(24);
    let authorize_url = build_authorize_url(
      ep,
      client_id,
      &redirect_uri,
      &pkce_challenge(&code_verifier),
      &state,
    )?;
    open_browser(&authorize_url)?;

    let code = tokio::select! {
      outcome = wait_for_authorization_code(listener, state, lang) => outcome,
      _ = cancel_rx => Err("已取消 Google 登录".to_string()),
      _ = tokio::time::sleep(LOGIN_TIMEOUT) => {
        Err("等待 Google 授权超时，请重新点击「使用 Google 登录」".to_string())
      }
    }?;

    let tokens = request_token(
      ep,
      &[
        ("client_id", client_id),
        ("client_secret", client_secret),
        ("code", code.as_str()),
        ("code_verifier", code_verifier.as_str()),
        ("grant_type", "authorization_code"),
        ("redirect_uri", redirect_uri.as_str()),
      ],
      true,
    )
    .await?;
    let refresh_token = tokens
      .refresh_token
      .filter(|t| !t.trim().is_empty())
      .ok_or_else(|| {
        "Google 未返回长期授权凭证，请到 Google 账号的第三方应用权限中移除此应用后重新登录"
          .to_string()
      })?;
    if let Some(access) = tokens.access_token.as_deref().filter(|t| !t.is_empty()) {
      store_access_token(
        cache_key(ep, client_id, refresh_token.trim()),
        access,
        tokens.expires_in,
      );
    }
    let probe_cfg = CloudSyncRequestConfig {
      provider: crate::storage::CloudSyncProvider::GoogleDrive,
      url: String::new(),
      username: client_id.to_string(),
      password: client_secret.to_string(),
      filename: None,
      auth_header_name: String::new(),
      auth_token: refresh_token.clone(),
      gist_id: String::new(),
      slot_id: String::new(),
      sync_realtime_enabled: false,
    };
    // 帳號名稱只用來顯示；查不到（例如尚未啟用 Drive API）不影響登入結果，
    // 之後按「測試連線」會把真正的原因說清楚。
    let account = fetch_account_label(ep, &probe_cfg).await.unwrap_or_default();
    Ok(GoogleDriveLoginResult {
      refresh_token,
      account,
    })
  }

  #[cfg(test)]
  mod tests {
    use super::super::builtin_client_from;
    use super::*;
    use std::sync::Arc;

    // 一個只夠測試用的本機 HTTP 伺服器，模擬 Google 的權杖端點與 Drive API。
    #[derive(Default)]
    struct MockState {
      base: String,
      files: Vec<(String, String, String)>,
      sessions: HashMap<String, Option<String>>,
      session_names: HashMap<String, String>,
      next_id: u32,
      expected_challenge: Option<String>,
      valid_access: Vec<String>,
      refresh_calls: u32,
      last_token_client_id: String,
      last_token_client_secret: String,
      reject_bearer_once: bool,
      drive_disabled: bool,
      foreign_session_host: bool,
      log: Vec<String>,
    }

    type Shared = Arc<Mutex<MockState>>;

    fn json(status: u16, value: serde_json::Value) -> (u16, Vec<(String, String)>, String) {
      (
        status,
        vec![("Content-Type".to_string(), "application/json".to_string())],
        value.to_string(),
      )
    }

    fn route(
      st: &mut MockState,
      method: &str,
      target: &str,
      headers: &HashMap<String, String>,
      body: &str,
    ) -> (u16, Vec<(String, String)>, String) {
      let (path, query) = target.split_once('?').unwrap_or((target, ""));
      let params: HashMap<String, String> = url::form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect();
      st.log.push(format!("{method} {path}"));

      if method == "POST" && path == "/token" {
        let form: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
          .into_owned()
          .collect();
        let field = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        st.last_token_client_id = field("client_id").to_string();
        st.last_token_client_secret = field("client_secret").to_string();
        let known_client = (field("client_id")
          == "1234567890-abc123def456.apps.googleusercontent.com"
          && field("client_secret") == "secret-1")
          || (field("client_id") == "9876543210-builtin123.apps.googleusercontent.com"
            && field("client_secret") == "builtin-secret-1");
        if !known_client {
          return json(401, serde_json::json!({ "error": "invalid_client" }));
        }
        return match field("grant_type") {
          "authorization_code" => {
            let challenge = pkce_challenge(field("code_verifier"));
            let pkce_ok = st.expected_challenge.as_deref() == Some(challenge.as_str());
            if field("code") == "good-code"
              && pkce_ok
              && field("redirect_uri").starts_with("http://127.0.0.1:")
            {
              st.valid_access = vec!["at-login".to_string()];
              json(
                200,
                serde_json::json!({
                  "access_token": "at-login",
                  "expires_in": 3599,
                  "refresh_token": "rt-1",
                  "scope": SCOPE,
                  "token_type": "Bearer"
                }),
              )
            } else {
              json(
                400,
                serde_json::json!({ "error": "invalid_grant", "error_description": "Bad Request" }),
              )
            }
          }
          "refresh_token" if field("refresh_token") == "rt-1" => {
            st.refresh_calls += 1;
            let token = format!("at-refresh-{}", st.refresh_calls);
            st.valid_access = vec![token.clone()];
            json(
              200,
              serde_json::json!({ "access_token": token, "expires_in": 3599, "token_type": "Bearer" }),
            )
          }
          _ => json(
            400,
            serde_json::json!({
              "error": "invalid_grant",
              "error_description": "Token has been expired or revoked."
            }),
          ),
        };
      }

      let bearer = headers
        .get("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
      if st.reject_bearer_once {
        st.reject_bearer_once = false;
        st.valid_access.clear();
      }
      if !st.valid_access.iter().any(|t| t == bearer) {
        return json(
          401,
          serde_json::json!({ "error": { "code": 401, "message": "Invalid Credentials" } }),
        );
      }
      if st.drive_disabled {
        return json(
          403,
          serde_json::json!({ "error": {
            "code": 403,
            "message": "Google Drive API has not been used in project 123 before or it is disabled.",
            "errors": [{ "reason": "accessNotConfigured" }]
          } }),
        );
      }

      if method == "GET" && path == "/drive/v3/about" {
        assert_eq!(
          params.get("fields").map(String::as_str),
          Some("user(displayName,emailAddress)")
        );
        return json(
          200,
          serde_json::json!({ "user": { "displayName": "Test User", "emailAddress": "tester@example.com" } }),
        );
      }
      if method == "GET" && path == "/drive/v3/files" {
        assert_eq!(params.get("spaces").map(String::as_str), Some("appDataFolder"));
        let q = params.get("q").cloned().unwrap_or_default();
        let wanted = q
          .strip_prefix("name = '")
          .and_then(|rest| rest.strip_suffix('\''))
          .unwrap_or("")
          .replace("\\'", "'")
          .replace("\\\\", "\\");
        let found: Vec<serde_json::Value> = st
          .files
          .iter()
          .rev()
          .filter(|(_, name, _)| *name == wanted)
          .map(|(id, name, content)| {
            serde_json::json!({ "id": id, "name": name, "size": content.len().to_string() })
          })
          .collect();
        return json(200, serde_json::json!({ "files": found }));
      }
      if let Some(id) = path.strip_prefix("/drive/v3/files/") {
        if method == "GET" && params.get("alt").map(String::as_str) == Some("media") {
          return match st.files.iter().find(|(fid, _, _)| fid == id) {
            Some((_, _, content)) => (200, Vec::new(), content.clone()),
            None => json(
              404,
              serde_json::json!({ "error": { "code": 404, "message": "File not found." } }),
            ),
          };
        }
      }
      let resumable = params.get("uploadType").map(String::as_str) == Some("resumable");
      if resumable && (path == "/upload/drive/v3/files" || path.starts_with("/upload/drive/v3/files/")) {
        assert!(headers.contains_key("x-upload-content-length"));
        st.next_id += 1;
        let sid = format!("s{}", st.next_id);
        if method == "POST" && path == "/upload/drive/v3/files" {
          let meta: serde_json::Value = serde_json::from_str(body).unwrap();
          assert_eq!(meta["parents"][0], "appDataFolder");
          st.session_names
            .insert(sid.clone(), meta["name"].as_str().unwrap().to_string());
          st.sessions.insert(sid.clone(), None);
        } else if method == "PATCH" {
          let id = path.trim_start_matches("/upload/drive/v3/files/").to_string();
          if !st.files.iter().any(|(fid, _, _)| *fid == id) {
            return json(
              404,
              serde_json::json!({ "error": { "code": 404, "message": "File not found." } }),
            );
          }
          st.sessions.insert(sid.clone(), Some(id));
        } else {
          return json(405, serde_json::json!({}));
        }
        let host = if st.foreign_session_host {
          "http://203.0.113.9:9".to_string()
        } else {
          st.base.clone()
        };
        return (
          200,
          vec![("Location".to_string(), format!("{host}/session/{sid}"))],
          String::new(),
        );
      }
      if method == "PUT" {
        if let Some(sid) = path.strip_prefix("/session/") {
          return match st.sessions.remove(sid) {
            Some(Some(id)) => {
              if let Some(file) = st.files.iter_mut().find(|(fid, _, _)| *fid == id) {
                file.2 = body.to_string();
              }
              json(200, serde_json::json!({ "id": id }))
            }
            Some(None) => {
              st.next_id += 1;
              let id = format!("file-{}", st.next_id);
              let name = st.session_names.remove(sid).unwrap_or_default();
              st.files.push((id.clone(), name, body.to_string()));
              json(200, serde_json::json!({ "id": id }))
            }
            None => json(404, serde_json::json!({})),
          };
        }
      }
      json(
        404,
        serde_json::json!({ "error": { "code": 404, "message": "unknown mock route" } }),
      )
    }

    async fn serve_connection(mut socket: tokio::net::TcpStream, shared: Shared) {
      let mut raw: Vec<u8> = Vec::new();
      let mut buf = [0u8; 4096];
      let head_end = loop {
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
          break pos + 4;
        }
        match socket.read(&mut buf).await {
          Ok(0) | Err(_) => return,
          Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
      };
      let head = String::from_utf8_lossy(&raw[..head_end]).into_owned();
      let mut lines = head.lines();
      let request_line = lines.next().unwrap_or("").to_string();
      let mut headers: HashMap<String, String> = HashMap::new();
      for line in lines {
        if let Some((k, v)) = line.split_once(':') {
          headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
      }
      let want = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
      while raw.len() < head_end + want {
        match socket.read(&mut buf).await {
          Ok(0) | Err(_) => break,
          Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
      }
      let body = String::from_utf8_lossy(&raw[head_end..]).into_owned();
      let mut parts = request_line.split_whitespace();
      let method = parts.next().unwrap_or("").to_string();
      let target = parts.next().unwrap_or("").to_string();
      let (status, extra, payload) = {
        let mut st = shared.lock().unwrap();
        route(&mut st, &method, &target, &headers, &body)
      };
      let mut resp = format!(
        "HTTP/1.1 {status} MOCK\r\nContent-Length: {}\r\nConnection: close\r\n",
        payload.len()
      );
      for (k, v) in extra {
        resp.push_str(&format!("{k}: {v}\r\n"));
      }
      resp.push_str("\r\n");
      resp.push_str(&payload);
      let _ = socket.write_all(resp.as_bytes()).await;
      let _ = socket.shutdown().await;
    }

    async fn start_mock() -> (Endpoints, Shared) {
      let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
      let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
      let shared: Shared = Arc::new(Mutex::new(MockState {
        base: base.clone(),
        ..MockState::default()
      }));
      let accept_state = Arc::clone(&shared);
      tokio::spawn(async move {
        loop {
          let Ok((socket, _)) = listener.accept().await else {
            break;
          };
          tokio::spawn(serve_connection(socket, Arc::clone(&accept_state)));
        }
      });
      let ep = Endpoints {
        auth: format!("{base}/auth"),
        token: format!("{base}/token"),
        api: format!("{base}/drive/v3"),
        upload: format!("{base}/upload/drive/v3"),
      };
      (ep, shared)
    }

    fn config(refresh_token: &str) -> CloudSyncRequestConfig {
      CloudSyncRequestConfig {
        provider: crate::storage::CloudSyncProvider::GoogleDrive,
        url: String::new(),
        username: "1234567890-abc123def456.apps.googleusercontent.com".to_string(),
        password: "secret-1".to_string(),
        filename: None,
        auth_header_name: String::new(),
        auth_token: refresh_token.to_string(),
        gist_id: String::new(),
        slot_id: String::new(),
        sync_realtime_enabled: false,
      }
    }

    /// 假裝是瀏覽器：對本機回呼網址送一個 GET，回傳（狀態列, 內容）。
    async fn browser_get(redirect_uri: &str, path_and_query: &str) -> (String, String) {
      let authority = redirect_uri.trim_start_matches("http://");
      let mut socket = tokio::net::TcpStream::connect(authority).await.unwrap();
      let req = format!("GET {path_and_query} HTTP/1.1\r\nHost: {authority}\r\n\r\n");
      socket.write_all(req.as_bytes()).await.unwrap();
      let mut raw = Vec::new();
      let _ = socket.read_to_end(&mut raw).await;
      let text = String::from_utf8_lossy(&raw).into_owned();
      let status = text.lines().next().unwrap_or("").to_string();
      (status, text)
    }

    fn query_map(authorize_url: &str) -> HashMap<String, String> {
      url::Url::parse(authorize_url)
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
    }

    #[tokio::test]
    async fn login_flow_scenarios() {
      let (ep, shared) = start_mock().await;

      // 1) 正常登入：先來一個不相干的請求和一個 state 不對的請求，都不該影響結果。
      let state_for_browser = Arc::clone(&shared);
      let seen_pages: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
      let pages = Arc::clone(&seen_pages);
      let result = login(&ep, " 1234567890-abc123def456.apps.googleusercontent.com ", "secret-1", Some("zh-TW"), move |authorize_url| {
        let q = query_map(authorize_url);
        assert!(authorize_url.starts_with(&format!("{}/auth?", state_for_browser.lock().unwrap().base)));
        assert_eq!(q["client_id"], "1234567890-abc123def456.apps.googleusercontent.com");
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["scope"], SCOPE);
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["access_type"], "offline");
        assert!(q["redirect_uri"].starts_with("http://127.0.0.1:"));
        assert!(q["state"].len() >= 20);
        state_for_browser.lock().unwrap().expected_challenge = Some(q["code_challenge"].clone());
        let redirect = q["redirect_uri"].clone();
        let state = q["state"].clone();
        tokio::spawn(async move {
          let a = browser_get(&redirect, "/favicon.ico").await;
          let b = browser_get(&redirect, "/?state=someone-else&code=good-code").await;
          let c = browser_get(&redirect, &format!("/?state={state}&code=good-code&scope=x")).await;
          pages.lock().unwrap().extend([a, b, c]);
        });
        Ok(())
      })
      .await
      .expect("login should succeed");
      assert_eq!(result.refresh_token, "rt-1");
      assert_eq!(result.account, "tester@example.com");
      tokio::time::sleep(Duration::from_millis(50)).await;
      {
        let pages = seen_pages.lock().unwrap();
        assert_eq!(pages.len(), 3);
        assert!(pages[0].0.contains("404"), "{:?}", pages[0].0);
        assert!(pages[1].0.contains("400"), "{:?}", pages[1].0);
        assert!(pages[2].0.contains("200"), "{:?}", pages[2].0);
        assert!(pages[2].1.contains("Google 授權已完成"));
      }
      // 登入拿到的存取權杖直接沿用，不該多換一次。
      assert_eq!(shared.lock().unwrap().refresh_calls, 0);

      // 2) 使用者在 Google 頁面按了取消。
      let denied = login(&ep, "1234567890-abc123def456.apps.googleusercontent.com", "secret-1", None, |authorize_url| {
        let q = query_map(authorize_url);
        let redirect = q["redirect_uri"].clone();
        let state = q["state"].clone();
        tokio::spawn(async move {
          browser_get(&redirect, &format!("/?state={state}&error=access_denied")).await;
        });
        Ok(())
      })
      .await
      .unwrap_err();
      assert_eq!(denied, "已取消 Google 授权");

      // 3) 在等待瀏覽器時按「取消」。
      let cancelled = login(&ep, "1234567890-abc123def456.apps.googleusercontent.com", "secret-1", None, |_| {
        tokio::spawn(async {
          tokio::time::sleep(Duration::from_millis(50)).await;
          cancel_login();
        });
        Ok(())
      })
      .await
      .unwrap_err();
      assert_eq!(cancelled, "已取消 Google 登录");

      // 4) 用戶端密鑰填錯：權杖端點拒絕。
      let state_for_browser = Arc::clone(&shared);
      let wrong_secret = login(&ep, "1234567890-abc123def456.apps.googleusercontent.com", "nope", None, move |authorize_url| {
        let q = query_map(authorize_url);
        state_for_browser.lock().unwrap().expected_challenge = Some(q["code_challenge"].clone());
        let redirect = q["redirect_uri"].clone();
        let state = q["state"].clone();
        tokio::spawn(async move {
          browser_get(&redirect, &format!("/?state={state}&code=good-code")).await;
        });
        Ok(())
      })
      .await
      .unwrap_err();
      assert!(wrong_secret.contains("客户端 ID 或客户端密钥不正确"), "{wrong_secret}");

      // 5) 瀏覽器打不開。
      let no_browser = login(&ep, "1234567890-abc123def456.apps.googleusercontent.com", "secret-1", None, |_| {
        Err("打开系统浏览器失败".to_string())
      })
      .await
      .unwrap_err();
      assert_eq!(no_browser, "打开系统浏览器失败");

      // 6) 沒填用戶端 ID 不會開瀏覽器。
      let missing = login(&ep, "  ", "secret-1", None, |_| panic!("must not open the browser"))
        .await
        .unwrap_err();
      assert!(missing.contains("客户端 ID"));
    }

    #[tokio::test]
    async fn upload_download_roundtrip() {
      let (ep, shared) = start_mock().await;
      let cfg = config("rt-1");

      let first = test_connection(&ep, &cfg).await.unwrap();
      assert!(first.ok && !first.file_exists);
      assert!(first.message.contains("tester@example.com"));
      assert!(first.message.contains("尚无备份"));
      let missing = download_bundle(&ep, &cfg).await.unwrap_err();
      assert!(missing.contains("尚无"), "{missing}");

      let remote = upload_bundle(&ep, &cfg, "ENCRYPTED-1".to_string()).await.unwrap();
      assert_eq!(remote, "Google Drive appDataFolder/maam-sync.maam");
      {
        let st = shared.lock().unwrap();
        assert_eq!(st.files.len(), 1);
        assert_eq!(st.files[0].1, "maam-sync.maam");
        assert_eq!(st.files[0].2, "ENCRYPTED-1");
        assert!(st.log.iter().any(|l| l == "POST /upload/drive/v3/files"));
      }
      assert!(test_connection(&ep, &cfg).await.unwrap().file_exists);
      assert_eq!(download_bundle(&ep, &cfg).await.unwrap(), "ENCRYPTED-1");

      // 第二次上傳要覆寫同一個檔案，而不是再建一個同名檔。
      let big = "Z".repeat(6 * 1024 * 1024);
      upload_bundle(&ep, &cfg, big.clone()).await.unwrap();
      {
        let st = shared.lock().unwrap();
        assert_eq!(st.files.len(), 1);
        assert_eq!(st.files[0].2.len(), big.len());
        let id = st.files[0].0.clone();
        assert!(st.log.iter().any(|l| *l == format!("PATCH /upload/drive/v3/files/{id}")));
      }
      assert_eq!(download_bundle(&ep, &cfg).await.unwrap().len(), big.len());

      // 換一個檔名就是另一份備份。
      let mut other = config("rt-1");
      other.filename = Some("o'brien \\ 備份.maam".to_string());
      assert!(!test_connection(&ep, &other).await.unwrap().file_exists);
      upload_bundle(&ep, &other, "OTHER".to_string()).await.unwrap();
      assert_eq!(download_bundle(&ep, &other).await.unwrap(), "OTHER");
      assert_eq!(download_bundle(&ep, &cfg).await.unwrap().len(), big.len());
      assert_eq!(shared.lock().unwrap().files.len(), 2);

      // 整段流程只換過一次存取權杖。
      assert_eq!(shared.lock().unwrap().refresh_calls, 1);

      let too_big = "x".repeat(MAX_SYNC_BODY_BYTES + 1);
      assert!(upload_bundle(&ep, &cfg, too_big).await.unwrap_err().contains("体积超出限制"));
    }

    #[tokio::test]
    async fn expired_access_token_is_refreshed_once() {
      let (ep, shared) = start_mock().await;
      let cfg = config("rt-1");
      test_connection(&ep, &cfg).await.unwrap();
      assert_eq!(shared.lock().unwrap().refresh_calls, 1);
      shared.lock().unwrap().reject_bearer_once = true;
      test_connection(&ep, &cfg).await.unwrap();
      assert_eq!(shared.lock().unwrap().refresh_calls, 2);
      test_connection(&ep, &cfg).await.unwrap();
      assert_eq!(shared.lock().unwrap().refresh_calls, 2);
    }

    #[tokio::test]
    async fn failures_are_explained_and_not_mistaken_for_an_empty_cloud() {
      let (ep, shared) = start_mock().await;
      let benign = |msg: &str| msg.contains("404") || msg.contains("尚无") || msg.contains("不存在");

      let revoked = download_bundle(&ep, &config("rt-revoked")).await.unwrap_err();
      assert!(revoked.contains("已过期或已被撤销"), "{revoked}");
      assert!(!benign(&revoked));

      let mut wrong_client = config("rt-1");
      wrong_client.password = "nope".to_string();
      let msg = test_connection(&ep, &wrong_client).await.unwrap_err();
      assert!(msg.contains("客户端 ID 或客户端密钥不正确"), "{msg}");
      assert!(!benign(&msg));

      shared.lock().unwrap().drive_disabled = true;
      let disabled = upload_bundle(&ep, &config("rt-1"), "DATA".to_string()).await.unwrap_err();
      assert!(disabled.contains("尚未启用 Google Drive API"), "{disabled}");
      assert!(!benign(&disabled));
      shared.lock().unwrap().drive_disabled = false;

      shared.lock().unwrap().foreign_session_host = true;
      let foreign = upload_bundle(&ep, &config("rt-1"), "DATA".to_string()).await.unwrap_err();
      assert!(foreign.contains("上传地址"), "{foreign}");
      assert!(shared.lock().unwrap().files.is_empty());

      let not_logged_in = download_bundle(&ep, &config("  ")).await.unwrap_err();
      assert!(not_logged_in.contains("使用 Google 登录"));
      assert!(!benign(&not_logged_in));
    }

    #[test]
    fn validate_client_id_table() {
      super::super::set_builtin_client_override_for_test(Some(None));
      for ok in [
        "1234567890-abc123def456.apps.googleusercontent.com",
        "533832195920.apps.googleusercontent.com",
        " 1234567890-abc123def456.apps.googleusercontent.com ",
      ] {
        assert!(validate_client_id(ok).is_ok(), "{ok}");
      }
      for bad in [
        "someone@example.com",
        "lf4fq52h4jgkbk1q7d39.apps.googleusercontent.com",
        "1234567890-abc",
        "GOCSPX-abcdef",
        "1234567890-abc 123.apps.googleusercontent.com",
        "1234567890-abc\t123.apps.googleusercontent.com",
      ] {
        let err = validate_client_id(bad).unwrap_err();
        assert_eq!(
          err,
          "这不是完整的 Google OAuth 客户端 ID。完整的 ID 以数字开头、以 .apps.googleusercontent.com 结尾，请从 Google Cloud 控制台复制，或直接粘贴下载的 JSON 内容",
          "{bad}"
        );
      }
      let long_id = format!("{}1234567890.apps.googleusercontent.com", "1".repeat(300));
      assert!(validate_client_id(&long_id).is_err());
      assert_eq!(
        validate_client_id("").unwrap_err(),
        "请填写有效的 Google OAuth 客户端 ID"
      );
      assert_eq!(
        validate_client_id("   ").unwrap_err(),
        "请填写有效的 Google OAuth 客户端 ID"
      );
      super::super::set_builtin_client_override_for_test(None);
    }

    #[test]
    fn builtin_client_from_cases() {
      assert_eq!(builtin_client_from(None, None), None);
      assert_eq!(builtin_client_from(None, Some("secret-1")), None);
      assert_eq!(
        builtin_client_from(
          Some("1234567890-abc123def456.apps.googleusercontent.com"),
          None
        ),
        None
      );
      assert_eq!(builtin_client_from(Some(""), Some("secret-1")), None);
      assert_eq!(builtin_client_from(Some("   "), Some("secret-1")), None);
      assert_eq!(
        builtin_client_from(
          Some("1234567890-abc123def456.apps.googleusercontent.com"),
          Some("")
        ),
        None
      );
      assert_eq!(
        builtin_client_from(
          Some("1234567890-abc123def456.apps.googleusercontent.com"),
          Some("   ")
        ),
        None
      );
      assert_eq!(
        builtin_client_from(Some("someone@example.com"), Some("secret-1")),
        None
      );
      assert_eq!(
        builtin_client_from(
          Some("lf4fq52h4jgkbk1q7d39.apps.googleusercontent.com"),
          Some("secret-1")
        ),
        None
      );
      assert_eq!(
        builtin_client_from(
          Some("1234567890-abc123def456.apps.googleusercontent.com"),
          Some("has space")
        ),
        None
      );
      assert_eq!(
        builtin_client_from(
          Some(" 1234567890-abc123def456.apps.googleusercontent.com "),
          Some(" secret-1 ")
        ),
        Some(("1234567890-abc123def456.apps.googleusercontent.com", "secret-1"))
      );
    }

    #[test]
    fn resolve_client_precedence() {
      super::super::set_builtin_client_override_for_test(Some(Some((
        "9876543210-builtin123.apps.googleusercontent.com",
        "builtin-secret-1",
      ))));
      assert_eq!(
        resolve_client(
          "1234567890-abc123def456.apps.googleusercontent.com",
          "secret-1"
        )
        .unwrap(),
        ("1234567890-abc123def456.apps.googleusercontent.com", "secret-1")
      );
      assert_eq!(
        resolve_client(
          " 1234567890-abc123def456.apps.googleusercontent.com ",
          " secret-1 "
        )
        .unwrap(),
        ("1234567890-abc123def456.apps.googleusercontent.com", "secret-1")
      );
      assert_eq!(
        resolve_client("", "").unwrap(),
        ("9876543210-builtin123.apps.googleusercontent.com", "builtin-secret-1")
      );
      assert_eq!(
        resolve_client("   ", "ignored").unwrap(),
        ("9876543210-builtin123.apps.googleusercontent.com", "builtin-secret-1")
      );
      assert!(resolve_client("someone@example.com", "secret-1").is_err());
      super::super::set_builtin_client_override_for_test(Some(None));
      assert_eq!(
        resolve_client("", "").unwrap_err(),
        "此版本没有内置 Google 登录，请先填写自己的 OAuth 客户端 ID"
      );
      assert_eq!(
        resolve_client("   ", "secret-1").unwrap_err(),
        "此版本没有内置 Google 登录，请先填写自己的 OAuth 客户端 ID"
      );
      super::super::set_builtin_client_override_for_test(None);
    }

    #[tokio::test]
    async fn builtin_client_roundtrip_with_empty_config() {
      super::super::set_builtin_client_override_for_test(Some(Some((
        "9876543210-builtin123.apps.googleusercontent.com",
        "builtin-secret-1",
      ))));
      let (ep, shared) = start_mock().await;
      let mut cfg = config("rt-1");
      cfg.username = String::new();
      cfg.password = String::new();
      let result = test_connection(&ep, &cfg).await.unwrap();
      assert!(result.ok);
      {
        let st = shared.lock().unwrap();
        assert_eq!(
          st.last_token_client_id,
          "9876543210-builtin123.apps.googleusercontent.com"
        );
        assert_eq!(st.last_token_client_secret, "builtin-secret-1");
        assert_eq!(st.refresh_calls, 1);
      }
      upload_bundle(&ep, &cfg, "BUILTIN-DATA".to_string())
        .await
        .unwrap();
      assert_eq!(download_bundle(&ep, &cfg).await.unwrap(), "BUILTIN-DATA");
      super::super::set_builtin_client_override_for_test(None);
    }

    #[test]
    fn helpers_behave() {
      assert_eq!(drive_query_literal("a'b\\c"), "a\\'b\\\\c");
      assert_eq!(safe_file_id(" 1AbC-_9 ").unwrap(), "1AbC-_9");
      assert!(safe_file_id("abc/../x").is_err());
      assert!(safe_file_id("").is_err());

      let google = Endpoints::google();
      assert!(is_trusted_session_url(
        &google,
        "https://www.googleapis.com/upload/drive/v3/files?uploadType=resumable&upload_id=abc"
      ));
      assert!(!is_trusted_session_url(&google, "http://www.googleapis.com/upload/x"));
      assert!(!is_trusted_session_url(&google, "https://googleapis.com.evil.example/upload"));
      assert!(!is_trusted_session_url(&google, "https://evil.example/?h=.googleapis.com"));
      assert!(!is_trusted_session_url(&google, "not a url"));

      assert_eq!(
        pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
      );
      assert_ne!(random_urlsafe(24), random_urlsafe(24));
      assert!(random_urlsafe(48).len() >= 43);

      let url = build_authorize_url(&google, "id.apps.googleusercontent.com", "http://127.0.0.1:1234", "ch", "st").unwrap();
      assert!(url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
      assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A1234"));
      assert!(url.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fdrive.appdata"));

      assert!(validate_config(&config("rt-1")).is_ok());
      let mut bad = config("rt-1");
      bad.username = "has space".to_string();
      assert!(validate_config(&bad).is_err());
      let mut long_name = config("rt-1");
      long_name.filename = Some("n".repeat(129));
      assert!(validate_config(&long_name).is_err());

      assert!(token_error(400, "{\"error\":\"invalid_grant\"}", true).contains("授权码无效"));
      assert!(token_error(400, "{\"error\":\"invalid_request\",\"error_description\":\"client_secret is missing.\"}", true).contains("缺少客户端密钥"));
      assert_eq!(token_error(503, "<html>", false), "Google 授权请求失败（HTTP 503）");
      assert!(drive_error(403, "{\"error\":{\"errors\":[{\"reason\":\"storageQuotaExceeded\"}]}}").contains("空间不足"));
      assert!(drive_error(429, "").contains("过于频繁"));
      assert!(drive_error(502, "").contains("HTTP 502"));
      assert_eq!(clip("a\nb", 10), "a b");
      assert_eq!(clip("abcdef", 3), "abc…");
    }
  }
}

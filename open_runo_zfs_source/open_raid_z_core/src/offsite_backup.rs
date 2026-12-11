//! 一時退避先(`OffsiteBackupTarget`)抽象化。
//!
//! HDD読み書き中の電源断・USB切断・SATA切断・LAN切断・WiFi切断に
//! 備えて、ジャーナルセグメント(切断直前まで届いていた書き込み内容)を
//! あらかじめ設定した退避先へ複製しておくための抽象化。
//!
//! 対応する退避先(過剰実装を避け、実在し保守されている主要な
//! クレートで実現できるものに限定):
//! - [`EmailBackupTarget`]: SMTP経由でジャーナルセグメントを添付ファイル
//!   として送信する(`lettre`クレート)。**送信専用**(IMAP等での
//!   受信箱からの自動取得は本リポジトリのスコープ外、詳細は下記参照)。
//! - [`GoogleDriveBackupTarget`]: Google Drive REST API v3
//!   (`files.create`/`files.get`/`files.list`)。**このソフトウェアが
//!   ユーザーの代わりにOAuth2認証を行うことは絶対にしない**——
//!   ユーザー自身が発行済みのアクセストークン/リフレッシュトークンを
//!   環境変数経由で受け取るだけ(DuckDNS連携等、既存のエコシステム方針
//!   と同じ)。
//! - [`SftpBackupTarget`]: 汎用SFTP(レンタルサーバー/VPSのバックアップ
//!   フォルダ向け)。外部依存なしの自前SSHクライアント`rstd-ssh`
//!   (aon-co-jp/RStd)を使う(2026-12-10に russh/russh-sftp から置き換え)。
//!
//! 秘密情報(SMTPパスワード・OAuth2トークン・SFTP認証情報)は、
//! 設定ファイル(TOML)には**環境変数名だけ**を書き、実際の値は
//! 実行時に環境変数から読む(コード・設定ファイルに平文で残さない)。
#![cfg(feature = "offsite_backup")]

use std::io::Read as _;

use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};

/// 一時退避先の共通インターフェース。
///
/// 実装は「初回セットアップ時に呼ばれる[`ensure_ready`]」
/// 「切断時に呼ばれる[`upload_segment`]」「自動復帰モードで呼ばれる
/// [`list_segments`]/[`download_segment`]/[`delete_segment`]」の
/// 4種類の操作を提供する。全てのメソッドが全ターゲットで意味を持つ
/// わけではない(例: Emailは送信専用)ため、対応しない操作は
/// `BridgeError::NotImplemented`ではなく`OffsiteBackupFailed`で
/// 「このターゲットは対応していません」と正直に返す。
///
/// [`ensure_ready`]: OffsiteBackupTarget::ensure_ready
/// [`upload_segment`]: OffsiteBackupTarget::upload_segment
/// [`list_segments`]: OffsiteBackupTarget::list_segments
/// [`download_segment`]: OffsiteBackupTarget::download_segment
/// [`delete_segment`]: OffsiteBackupTarget::delete_segment
pub trait OffsiteBackupTarget: Send + Sync {
    /// 診断・ログ用のターゲット名(例: `"email:smtp.example.com"`)。
    fn target_name(&self) -> String;

    /// 初回セットアップ時に呼ばれる。退避用フォルダ/宛先の存在確認・
    /// 作成を行う(例: SFTPならリモートディレクトリのmkdir -p、
    /// Googleドライブならバックアップ用フォルダのfind-or-create)。
    /// Emailのように「フォルダ」という概念が無いターゲットは、
    /// 接続確認(SMTP HELOなど)だけ行ってOkを返してよい。
    fn ensure_ready(&self) -> BridgeResult<()>;

    /// ジャーナルセグメント(`label`は`journal/<id>.entry`のような
    /// 識別名)を退避先へ送る。
    fn upload_segment(&self, label: &str, data: &[u8]) -> BridgeResult<()>;

    /// 退避先に残っている(まだローカルへ反映済みでない可能性がある)
    /// セグメントのラベル一覧を返す。自動復帰モードで使用。
    fn list_segments(&self) -> BridgeResult<Vec<String>> {
        Err(BridgeError::OffsiteBackupFailed(format!("{} は一覧取得(自動復帰)に対応していません", self.target_name())))
    }

    /// 指定ラベルのセグメント本体を取得する。自動復帰モードで使用。
    fn download_segment(&self, _label: &str) -> BridgeResult<Vec<u8>> {
        Err(BridgeError::OffsiteBackupFailed(format!(
            "{} はダウンロード(自動復帰)に対応していません",
            self.target_name()
        )))
    }

    /// 自動復帰モードでローカルへの反映が完了した後、退避先に残った
    /// セグメントを片付ける(運用ポリシー: 反映済みセグメントを退避先に
    /// 無期限に残さないための整理。失敗しても致命的ではない)。
    fn delete_segment(&self, _label: &str) -> BridgeResult<()> {
        Ok(())
    }
}

/// 環境変数からのみ秘密情報を読み込むヘルパー。
/// (このエコシステムの既存方針: 秘密情報は環境変数経由、平文保存禁止)
fn read_secret_env(var_name: &str) -> BridgeResult<String> {
    std::env::var(var_name).map_err(|_| {
        BridgeError::OffsiteBackupFailed(format!(
            "環境変数 {var_name} が設定されていません(秘密情報は環境変数経由で渡す設計のため)"
        ))
    })
}

// ============================= Email =============================

/// SMTP経由でジャーナルセグメントをメール添付として転送する退避先。
/// 送信専用(受信箱からの自動取得はスコープ外、下記`list_segments`参照)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailBackupTargetConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    /// SMTPパスワードを保持する環境変数名(値そのものは書かない)。
    pub smtp_password_env: String,
    pub from_address: String,
    pub to_address: String,
    /// テスト・ローカルSMTPリレー向け: trueならSTARTTLS/TLSを使わない
    /// 平文接続(実運用では必ずfalseにすること)。
    #[serde(default)]
    pub allow_plaintext_for_testing: bool,
}

pub struct EmailBackupTarget {
    config: EmailBackupTargetConfig,
}

impl EmailBackupTarget {
    pub fn new(config: EmailBackupTargetConfig) -> Self {
        Self { config }
    }

    fn build_transport(&self) -> BridgeResult<lettre::SmtpTransport> {
        use lettre::transport::smtp::authentication::Credentials;

        let password = read_secret_env(&self.config.smtp_password_env)?;
        let creds = Credentials::new(self.config.smtp_username.clone(), password);

        let builder = if self.config.allow_plaintext_for_testing {
            lettre::SmtpTransport::builder_dangerous(&self.config.smtp_host)
        } else {
            lettre::SmtpTransport::starttls_relay(&self.config.smtp_host)
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SMTPリレー構築失敗: {e}")))?
        };

        Ok(builder.port(self.config.smtp_port).credentials(creds).build())
    }
}

impl OffsiteBackupTarget for EmailBackupTarget {
    fn target_name(&self) -> String {
        format!("email:{}", self.config.smtp_host)
    }

    fn ensure_ready(&self) -> BridgeResult<()> {
        use lettre::transport::smtp::SmtpTransport;

        let transport: SmtpTransport = self.build_transport()?;
        transport.test_connection().map_err(|e| BridgeError::OffsiteBackupFailed(format!("SMTP接続確認失敗: {e}")))?;
        Ok(())
    }

    fn upload_segment(&self, label: &str, data: &[u8]) -> BridgeResult<()> {
        use lettre::message::header::ContentType;
        use lettre::message::{Attachment, MultiPart, SinglePart};
        use lettre::{Message, Transport};

        let email = Message::builder()
            .from(
                self.config
                    .from_address
                    .parse()
                    .map_err(|e| BridgeError::OffsiteBackupFailed(format!("差出人アドレスが不正です: {e}")))?,
            )
            .to(self
                .config
                .to_address
                .parse()
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("宛先アドレスが不正です: {e}")))?)
            .subject(format!("[open-raid-z] 切断時ジャーナル退避: {label}"))
            .multipart(
                MultiPart::mixed()
                    .singlepart(SinglePart::plain(format!(
                        "open-raid-zの切断耐性ジャーナルセグメントです。\n\
                         ラベル: {label}\n\
                         サイズ: {} bytes\n\
                         (自動復帰モードには対応していません。手動でIMAP等から取得・保存してください)",
                        data.len()
                    )))
                    .singlepart(
                        Attachment::new(label.to_string())
                            .body(data.to_vec(), ContentType::parse("application/octet-stream").unwrap()),
                    ),
            )
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("メール構築失敗: {e}")))?;

        let transport = self.build_transport()?;
        transport.send(&email).map_err(|e| BridgeError::OffsiteBackupFailed(format!("メール送信失敗: {e}")))?;
        Ok(())
    }

    // list_segments/download_segmentは既定実装のまま(未対応)。
    // 理由: メールは受信箱の検索・添付抽出にIMAP等の別プロトコルが
    // 必要で、このリポジトリのスコープ(過剰実装を避ける方針)を
    // 超えるため。自動復帰モードはSFTP/Googleドライブのみ対応する。
}

// ========================= Google Drive =========================

/// Google Drive REST API v3経由の退避先。
///
/// **重要**: このソフトウェアはOAuth2認証フロー自体を代行しない。
/// ユーザーが事前にGoogle Cloud Consoleでクライアント登録・同意画面を
/// 通過して取得済みの`refresh_token`/`client_id`/`client_secret`を
/// 環境変数として渡すだけであり、初回のトークン発行(ブラウザでの
/// ログイン・同意)はユーザー自身が行う前提(DuckDNS連携等と同じ、
/// エコシステム既存方針)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleDriveBackupTargetConfig {
    /// バックアップ先フォルダ名(無ければ`ensure_ready`で作成する)。
    pub backup_folder_name: String,
    /// OAuth2 クライアントID を保持する環境変数名。
    pub client_id_env: String,
    /// OAuth2 クライアントシークレットを保持する環境変数名。
    pub client_secret_env: String,
    /// ユーザー自身が事前取得済みのリフレッシュトークンを保持する環境変数名。
    pub refresh_token_env: String,
    /// テスト用: `https://www.googleapis.com`の代わりに使う起点URL
    /// (wiremockモックサーバーのURLを指す。本番では`None`のままでよい)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_base_url_override: Option<String>,
}

pub struct GoogleDriveBackupTarget {
    config: GoogleDriveBackupTargetConfig,
    folder_id: std::sync::Mutex<Option<String>>,
}

impl GoogleDriveBackupTarget {
    pub fn new(config: GoogleDriveBackupTargetConfig) -> Self {
        Self { config, folder_id: std::sync::Mutex::new(None) }
    }

    fn api_base(&self) -> String {
        self.config.api_base_url_override.clone().unwrap_or_else(|| "https://www.googleapis.com".to_string())
    }

    fn oauth_token_base(&self) -> String {
        self.config.api_base_url_override.clone().unwrap_or_else(|| "https://oauth2.googleapis.com".to_string())
    }

    /// リフレッシュトークンからアクセストークンを取得する
    /// (単発のHTTP POST。OAuth2「認可コード取得」フロー自体はユーザーが
    /// 別途完了済みという前提——ここではその後段の「更新」だけを行う)。
    fn fetch_access_token(&self) -> BridgeResult<String> {
        let client_id = read_secret_env(&self.config.client_id_env)?;
        let client_secret = read_secret_env(&self.config.client_secret_env)?;
        let refresh_token = read_secret_env(&self.config.refresh_token_env)?;

        let url = format!("{}/token", self.oauth_token_base());
        let resp: serde_json::Value = ureq::post(&url)
            .send_form([
                ("client_id", client_id.as_str()),
                ("client_secret", client_secret.as_str()),
                ("refresh_token", refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleトークン更新リクエスト失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleトークン応答の解析失敗: {e}")))?;

        resp.get("access_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| BridgeError::OffsiteBackupFailed("Googleトークン応答にaccess_tokenがありません".to_string()))
    }

    fn resolve_folder_id(&self, access_token: &str) -> BridgeResult<String> {
        if let Some(id) = self.folder_id.lock().unwrap().clone() {
            return Ok(id);
        }

        let query = format!(
            "mimeType='application/vnd.google-apps.folder' and name='{}' and trashed=false",
            self.config.backup_folder_name.replace('\'', "\\'")
        );
        let url = format!("{}/drive/v3/files", self.api_base());
        let resp: serde_json::Value = ureq::get(&url)
            .header("Authorization", &format!("Bearer {access_token}"))
            .query("q", &query)
            .call()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブfiles.list失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答の解析失敗: {e}")))?;

        if let Some(id) = resp
            .get("files")
            .and_then(|f| f.as_array())
            .and_then(|arr| arr.first())
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str())
        {
            *self.folder_id.lock().unwrap() = Some(id.to_string());
            return Ok(id.to_string());
        }

        // 見つからなければ新規作成(初回セットアップフローでの
        // 「バックアップフォルダを作成」動作)。
        let create_url = format!("{}/drive/v3/files", self.api_base());
        let created: serde_json::Value = ureq::post(&create_url)
            .header("Authorization", &format!("Bearer {access_token}"))
            .send_json(serde_json::json!({
                "name": self.config.backup_folder_name,
                "mimeType": "application/vnd.google-apps.folder",
            }))
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブフォルダ作成失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答の解析失敗: {e}")))?;

        let id = created
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                BridgeError::OffsiteBackupFailed("Googleドライブフォルダ作成応答にidがありません".to_string())
            })?
            .to_string();
        *self.folder_id.lock().unwrap() = Some(id.clone());
        Ok(id)
    }
}

impl OffsiteBackupTarget for GoogleDriveBackupTarget {
    fn target_name(&self) -> String {
        format!("google_drive:{}", self.config.backup_folder_name)
    }

    fn ensure_ready(&self) -> BridgeResult<()> {
        let token = self.fetch_access_token()?;
        self.resolve_folder_id(&token)?;
        Ok(())
    }

    fn upload_segment(&self, label: &str, data: &[u8]) -> BridgeResult<()> {
        let token = self.fetch_access_token()?;
        let folder_id = self.resolve_folder_id(&token)?;

        // multipart/related によるメタデータ+バイナリの単発アップロード
        // (Google Drive APIの標準的な小容量アップロード手順)。
        let boundary = "open_raid_z_offsite_boundary";
        let metadata = serde_json::json!({ "name": label, "parents": [folder_id] }).to_string();
        let mut body = Vec::new();
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n").as_bytes(),
        );
        body.extend_from_slice(format!("--{boundary}\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        body.extend_from_slice(data);
        body.extend_from_slice(format!("\r\n--{boundary}--").as_bytes());

        let url = format!("{}/upload/drive/v3/files?uploadType=multipart", self.api_base());
        ureq::post(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .header("Content-Type", &format!("multipart/related; boundary={boundary}"))
            .send(&body)
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブアップロード失敗: {e}")))?;
        Ok(())
    }

    fn list_segments(&self) -> BridgeResult<Vec<String>> {
        let token = self.fetch_access_token()?;
        let folder_id = self.resolve_folder_id(&token)?;

        let url = format!("{}/drive/v3/files", self.api_base());
        let resp: serde_json::Value = ureq::get(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .query("q", &format!("'{folder_id}' in parents and trashed=false"))
            .call()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブfiles.list失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答の解析失敗: {e}")))?;

        Ok(resp
            .get("files")
            .and_then(|f| f.as_array())
            .map(|arr| {
                arr.iter().filter_map(|f| f.get("name").and_then(|v| v.as_str()).map(|s| s.to_string())).collect()
            })
            .unwrap_or_default())
    }

    fn download_segment(&self, label: &str) -> BridgeResult<Vec<u8>> {
        let token = self.fetch_access_token()?;
        let folder_id = self.resolve_folder_id(&token)?;

        let url = format!("{}/drive/v3/files", self.api_base());
        let resp: serde_json::Value = ureq::get(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .query("q", &format!("'{folder_id}' in parents and name='{label}' and trashed=false"))
            .call()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブfiles.list失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答の解析失敗: {e}")))?;

        let file_id = resp
            .get("files")
            .and_then(|f| f.as_array())
            .and_then(|arr| arr.first())
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| BridgeError::OffsiteBackupFailed(format!("Googleドライブに{label}が見つかりません")))?;

        let download_url = format!("{}/drive/v3/files/{file_id}", self.api_base());
        let mut resp = ureq::get(&download_url)
            .header("Authorization", &format!("Bearer {token}"))
            .query("alt", "media")
            .call()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブダウンロード失敗: {e}")))?;

        let mut buf = Vec::new();
        resp.body_mut()
            .as_reader()
            .read_to_end(&mut buf)
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答本文の読み取り失敗: {e}")))?;
        Ok(buf)
    }

    fn delete_segment(&self, label: &str) -> BridgeResult<()> {
        let token = self.fetch_access_token()?;
        let folder_id = self.resolve_folder_id(&token)?;

        let url = format!("{}/drive/v3/files", self.api_base());
        let resp: serde_json::Value = ureq::get(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .query("q", &format!("'{folder_id}' in parents and name='{label}' and trashed=false"))
            .call()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブfiles.list失敗: {e}")))?
            .body_mut()
            .read_json()
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ応答の解析失敗: {e}")))?;

        if let Some(file_id) = resp
            .get("files")
            .and_then(|f| f.as_array())
            .and_then(|arr| arr.first())
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str())
        {
            let delete_url = format!("{}/drive/v3/files/{file_id}", self.api_base());
            ureq::delete(&delete_url)
                .header("Authorization", &format!("Bearer {token}"))
                .call()
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("Googleドライブ削除失敗: {e}")))?;
        }
        Ok(())
    }
}

// =============================== SFTP ===============================

/// 汎用SFTP(レンタルサーバー/VPSのバックアップフォルダ向け)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpBackupTargetConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    /// パスワード認証を使う場合の環境変数名(公開鍵認証を使う場合はNone)。
    #[serde(default)]
    pub password_env: Option<String>,
    /// リモートのバックアップ先ディレクトリ(無ければ`ensure_ready`で
    /// 作成する)。
    pub remote_backup_dir: String,
    /// TOFU(Trust On First Use)方式のホスト鍵検証に使うknown_hostsファイル
    /// (OpenSSHの`~/.ssh/known_hosts`と同様の役割、独自の簡易フォーマット
    /// `"host:port <openssh形式の公開鍵>"`を1行ずつ記録する)。
    /// 未設定(`None`)の場合は、環境変数`OPEN_RAID_Z_SFTP_KNOWN_HOSTS`、
    /// それも無ければ`./sftp_known_hosts`を使う(2026-12-11 変更。以前は
    /// 未設定だと検証せずに全部受け入れていた)。(1)
    /// 初回接続時はホスト鍵を無条件で信頼してこのファイルへ記録し、
    /// (2) 2回目以降の接続では記録済みの鍵と一致するかを検証し、
    /// 不一致なら接続を拒否する(中間者攻撃・DNSスプーフィング対策)。
    #[serde(default)]
    pub known_hosts_path: Option<std::path::PathBuf>,
}

pub struct SftpBackupTarget {
    config: SftpBackupTargetConfig,
}

struct SftpHostKeyHandler {
    /// known_hostsファイル内でのホスト識別キー(`"host:port"`)。
    host_key: String,
    known_hosts_path: std::path::PathBuf,
}

/// 設定が無いときのknown_hostsの場所。
fn default_known_hosts_path() -> std::path::PathBuf {
    std::env::var_os("OPEN_RAID_Z_SFTP_KNOWN_HOSTS").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from("./sftp_known_hosts"))
}

impl rstd_ssh::client::Handler for SftpHostKeyHandler {
    fn check_server_key(&mut self, server_public_key: &rstd_ssh::PublicKey) -> rstd_ssh::Result<bool> {
        let path = &self.known_hosts_path;
        // rstd-sshの`to_openssh`は russh 時代と同じ"ssh-ed25519 AAAA…"形式
        // (コメントなし)なので、既存のknown_hostsファイルはそのまま使える。
        let encoded = server_public_key.to_openssh();
        match known_hosts::lookup(path, &self.host_key) {
            Some(known) if known == encoded => Ok(true),
            Some(_mismatched) => {
                tracing::error!(
                    host = %self.host_key,
                    "SFTPホスト鍵が記録済みの鍵と一致しません(ホスト側の鍵変更、または中間者攻撃の可能性)。\
                     安全のため接続を拒否します。正当な鍵変更の場合は{path:?}から該当行を削除して再接続してください。"
                );
                Ok(false)
            }
            None => {
                // 記録できないまま受け入れると、毎回が「初回」になり検証が
                // 働かないので、記録に失敗したら接続を拒否する。
                if let Err(e) = known_hosts::append(path, &self.host_key, &encoded) {
                    tracing::error!(host = %self.host_key, error = %e, path = ?path, "known_hostsへ新規ホスト鍵を記録できないため、接続を拒否します");
                    return Ok(false);
                }
                tracing::info!(host = %self.host_key, path = ?path, "初回接続のためSFTPホスト鍵を信頼し、known_hostsへ記録しました(TOFU)");
                Ok(true)
            }
        }
    }
}

/// 独自の簡易known_hostsファイル(`"host:port <openssh形式の公開鍵>"`を
/// 1行ずつ記録する、OpenSSHの`~/.ssh/known_hosts`より単純なテキスト形式)。
mod known_hosts {
    use std::io::Write as _;
    use std::path::Path;

    pub fn lookup(path: &Path, host_key: &str) -> Option<String> {
        let content = std::fs::read_to_string(path).ok()?;
        for line in content.lines() {
            if let Some((h, key)) = line.split_once(' ') {
                if h == host_key {
                    return Some(key.to_string());
                }
            }
        }
        None
    }

    pub fn append(path: &Path, host_key: &str, encoded_key: &str) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
        writeln!(f, "{host_key} {encoded_key}")
    }
}

impl SftpBackupTarget {
    pub fn new(config: SftpBackupTargetConfig) -> Self {
        Self { config }
    }

    /// 接続・パスワード認証・SFTPサブシステム開始を行い、`f`を実行してから
    /// 切断する。rstd-ssh(依存は自前のrstd-cryptoのみ、同期API)を使うので
    /// tokioランタイムは不要。鍵交換はmlkem768x25519-sha256(ポスト量子)を
    /// 優先し、相手が未対応ならcurve25519-sha256になる。
    fn with_sftp<T>(&self, f: impl FnOnce(&mut rstd_ssh::sftp::SftpSession<'_>) -> BridgeResult<T>) -> BridgeResult<T> {
        let password = match &self.config.password_env {
            Some(var) => read_secret_env(var)?,
            None => {
                return Err(BridgeError::OffsiteBackupFailed(
                    "SFTP: password_envが未設定です(公開鍵認証は今回未対応、2026-07時点の既知の制約)".to_string(),
                ))
            }
        };
        let handler = SftpHostKeyHandler {
            host_key: format!("{}:{}", self.config.host, self.config.port),
            known_hosts_path: self.config.known_hosts_path.clone().unwrap_or_else(default_known_hosts_path),
        };
        let config = std::sync::Arc::new(rstd_ssh::client::Config::default());
        let mut session = rstd_ssh::client::connect(config, (self.config.host.as_str(), self.config.port), handler)
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SSH接続失敗: {e}")))?;
        let authenticated = session
            .authenticate_password(&self.config.username, &password)
            .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SSHパスワード認証失敗: {e}")))?;
        if !authenticated {
            return Err(BridgeError::OffsiteBackupFailed("SSHパスワード認証を拒否されました".to_string()));
        }
        let result = {
            let channel = session
                .channel_open_session()
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SSHチャンネル開設失敗: {e}")))?;
            let mut sftp = rstd_ssh::sftp::SftpSession::new(channel)
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SFTPセッション確立失敗: {e}")))?;
            let r = f(&mut sftp);
            let _ = sftp.close();
            r
        };
        let _ = session.disconnect(11, "bye", "");
        result
    }

    fn remote_path(&self, label: &str) -> String {
        format!("{}/{}", self.config.remote_backup_dir.trim_end_matches('/'), label)
    }
}

impl OffsiteBackupTarget for SftpBackupTarget {
    fn target_name(&self) -> String {
        format!("sftp:{}@{}:{}", self.config.username, self.config.host, self.config.remote_backup_dir)
    }

    fn ensure_ready(&self) -> BridgeResult<()> {
        self.with_sftp(|sftp| {
            // 既に存在すればOk(既存ディレクトリ)、無ければ作成する
            // (初回セットアップ時の「バックアップフォルダ作成」動作)。
            match sftp.create_dir(&self.config.remote_backup_dir) {
                Ok(()) => Ok(()),
                Err(_) => match sftp.metadata(&self.config.remote_backup_dir) {
                    Ok(_) => Ok(()),
                    Err(e) => {
                        Err(BridgeError::OffsiteBackupFailed(format!("SFTPバックアップフォルダ作成/確認失敗: {e}")))
                    }
                },
            }
        })
    }

    fn upload_segment(&self, label: &str, data: &[u8]) -> BridgeResult<()> {
        let path = self.remote_path(label);
        self.with_sftp(|sftp| {
            // ラベルに`site/相対パス`のようなサブフォルダーが含まれる場合、実SFTPサーバー
            // (open-web-serverの組み込みSFTP等)は親フォルダーを自動では作らないため、
            // 先頭から順に`mkdir -p`相当で作る(既に在る場合の失敗は無視する)。
            // モックのSFTPサーバーは親を自動作成するため、この不足は実サーバー相手の
            // 通し確認(2026-11-23)で初めて見つかった。
            {
                let mut acc = String::new();
                let parts: Vec<&str> = path.split('/').collect();
                for part in &parts[..parts.len().saturating_sub(1)] {
                    if part.is_empty() {
                        acc.push('/');
                        continue;
                    }
                    if !acc.is_empty() && !acc.ends_with('/') {
                        acc.push('/');
                    }
                    acc.push_str(part);
                    let _ = sftp.create_dir(&acc);
                }
            }
            // rstd-sshの`write`は open(CREATE|TRUNCATE|WRITE)→全書き込みの応答待ち→
            // CLOSEの応答待ちまで済ませてから戻るので、戻った時点でリモートへ反映済み。
            sftp.write(&path, data).map_err(|e| BridgeError::OffsiteBackupFailed(format!("SFTP書き込み失敗: {e}")))
        })
    }

    fn list_segments(&self) -> BridgeResult<Vec<String>> {
        self.with_sftp(|sftp| {
            let entries = sftp
                .read_dir(&self.config.remote_backup_dir)
                .map_err(|e| BridgeError::OffsiteBackupFailed(format!("SFTPディレクトリ一覧取得失敗: {e}")))?;
            Ok(entries.into_iter().map(|e| e.file_name).filter(|n| n != "." && n != "..").collect())
        })
    }

    fn download_segment(&self, label: &str) -> BridgeResult<Vec<u8>> {
        let path = self.remote_path(label);
        self.with_sftp(|sftp| sftp.read(&path).map_err(|e| BridgeError::OffsiteBackupFailed(format!("SFTP読み取り失敗: {e}"))))
    }

    fn delete_segment(&self, label: &str) -> BridgeResult<()> {
        let path = self.remote_path(label);
        self.with_sftp(|sftp| sftp.remove_file(&path).map_err(|e| BridgeError::OffsiteBackupFailed(format!("SFTP削除失敗: {e}"))))
    }
}

#[cfg(test)]
mod host_key_tests {
    use super::*;
    use rstd_ssh::client::Handler as _;

    fn handler(path: std::path::PathBuf) -> SftpHostKeyHandler {
        SftpHostKeyHandler { host_key: "backup.example:22".into(), known_hosts_path: path }
    }

    /// 初回は記録して受け入れ、同じ鍵は受け入れ、違う鍵は拒否する。
    #[test]
    fn tofu_records_then_refuses_a_different_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kh");
        let ka = rstd_ssh::PrivateKey::generate_ed25519();
        let a = ka.public_key();
        let kb = rstd_ssh::PrivateKey::generate_ed25519();
        let b = kb.public_key();
        assert!(handler(path.clone()).check_server_key(&a).unwrap());
        assert!(std::fs::read_to_string(&path).unwrap().contains(&a.to_openssh()));
        assert!(handler(path.clone()).check_server_key(&a).unwrap());
        assert!(!handler(path).check_server_key(&b).unwrap(), "a changed host key must be refused");
    }

    /// 記録できない場所なら、検証が働かないので接続を拒否する。
    #[test]
    fn unwritable_known_hosts_refuses() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("not-a-dir");
        std::fs::write(&file, b"x").unwrap();
        let ka = rstd_ssh::PrivateKey::generate_ed25519();
        let a = ka.public_key();
        assert!(!handler(file.join("kh")).check_server_key(&a).unwrap());
    }

    /// 設定が無いときは既定の場所を使う(全部受け入れはしない)。
    #[test]
    fn default_path_is_used_when_unset() {
        assert_eq!(default_known_hosts_path().file_name().unwrap(), "sftp_known_hosts");
    }
}

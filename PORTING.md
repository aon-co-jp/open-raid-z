# PORTING.md — open-raid-z お引越しファイル

> 🎯 **移植時の前提(2026-08-29)**: aruaru-dbはRPoemとのSETで初めて
> 「REST API不要・Cosmo有料版互換」の価値が成立する(正本:
> aruaru-db/CLAUDE.md冒頭)。open-raid-zはaruaru-dbのZFS互換ストレージ
> 層としてのみ関与し、REST/APIキー管理の対象外。

> ⚠️ **2026-07-26 緊急引き継ぎ**: VPS上で`karu.tokyo`がHTTPS証明書無しの
> 状態(Let's Encryptレート制限、復旧目安2026-07-27 00:17:48 UTC頃)。
> どのリポジトリから作業を再開する場合も、まず本ファイルまたは
> `CLAUDE.md`のHANDOFF最新エントリを確認してください。詳細・復旧手順は
> `CLAUDE.md`参照。`open-web-server`のTLS証明書永続化バグ(再起動で
> 全ドメインのHTTPS証明書がメモリから消える)の恒久修正が
> `open-web-server`リポジトリ側で進行中——VPS上のこのサービスを
> 安易に再起動しないこと。 開発方針ファイル(`CLAUDE.md`)の見出しを
> 「設計思想＆開発方針＆開発環境ルール」へ改名しました
> (設計思想・開発方針・開発環境ルールを明確に区別)。移設先でも
> `CLAUDE.md`の内容を必ず確認してください。

> **2026-07-25(セッション末尾チェックポイント)**: 本リポジトリの
> `offsite_backup.rs`(Email/Googleドライブ/SFTP退避)は、
> open-easy-web/open-web-server/aruaru-dbの3リポジトリへ
> path依存として移植・再利用済み(`default-features = false`、
> `offsite_backup` feature)。同じ移植パターンを他プロジェクトへ
> 適用する場合は、各リポジトリのCLAUDE.md HANDOFF内の実装例を参照。

> **2026-07-26(シャットダウン前チェックポイント)**: `aruaru-db`側の
> `RaftWriter`実装は、内部可変性(`parking_lot::Mutex<Option<Arc<..>>>`)
> による「構築後の後付け注入」パターンへ更新済み——`Arc`共有後の
> インスタンスへ`offsite_backup`系の設定を注入する必要がある他
> プロジェクトは、この実装例を参照すると良い(詳細はaruaru-db側
> CLAUDE.mdの2026-07-25(続き2)HANDOFF参照)。


> このファイル1枚で、他プロジェクト/他マシンへ open-raid-z を
> 導入・移設できます。
>
> 対象バージョン: `open_raid_z_core` 0.0.1 / `zfs_accel_hlsl` /
> `open_runo_installer_core` 0.1.0(3クレート・170テスト
> [108 + 32 + 30]、`--no-default-features`のCPUフォールバック構成での
> 実測値。`foreign_fs`有効時はさらにext2/ext4読み取りブリッジの統合
> テスト8件が加わり、Windows実測112、Linux(WSL2、`fuse_backend`込み)115。
> `offsite_backup`有効時はEmail/Googleドライブ/SFTPのモック結合テスト
> 3件が加わり111)
> 最終更新: 2026-07-25

---

## 0. 配布インストーラー(2026-07-23追加)

`install.sh`(Linux、systemdは対象外——プールごとにディスク構成が異なる
ため、`orzctl`バイナリの`/usr/local/bin`配置のみ)/`install.ps1`
(Windows、WinFsp前提)/`.github/workflows/release.yml`(タグpushで
Linux x86_64・Windows x86_64向け`orzctl`を自動ビルドしGitHub Releasesへ
添付)を追加。**移植時の注意**: `open_raid_z_core`はワークスペール
ルート直下ではなく`open_runo_zfs_source/open_raid_z_core`という
ネストした位置にあるため、CI等でビルドする際は`working-directory`を
明示すること。また既定feature`gpu_accel`はdxc(DirectX Shader Compiler)
を要求するため、dxcの無い環境(多くのCI含む)では
`--no-default-features --features winfsp_backend,foreign_fs`
(Windows)/`fuse_backend,foreign_fs`(Linux)のように明示的に除外する
必要がある。

## 0.5. アンインストーラー + `orzctl status` + Web管理UI(2026-07-30追加)

- `uninstall.sh`/`uninstall.ps1`: `orzctl`バイナリのみ削除(プールデータは
  完全に分離された場所にあるため一切触れない設計)。
- `orzctl status`サブコマンド: 保存済みプールを開き(マウントしない)、
  ストライプ使用状況・データセット一覧をJSON出力(`rjson`経由、
  `json_status` feature既定ON)。Web管理UI等からの機械可読な問い合わせ用。
- `web/`(新規独立クレート): RPoem(`open-runo-poem-compat`)によるWeb
  管理UI。`orzctl status`をサブプロセス呼び出しし、管理者トークン
  (`OPEN_RAID_Z_ADMIN_TOKEN`)必須の`POST /api/create`、
  `OPEN_RAID_Z_READ_ONLY=1`によるread-onlyデモモードに対応。移植先でも
  同じ「CLIをサブプロセス呼び出しし、Web層は薄いラッパーに徹する」設計
  パターンを踏襲できる。

## 0.6. RAID6 GPUパリティアクセラレーション(`open-cuda`連携、2026-07-30)

NVMe RAID6のランダムアクセス低速化(parity write penalty)対策として、
`open-cuda`側にP-parity(XOR)・Q-parity(Reed-Solomon、GF(2^8))のGPU
カーネルを実装・実機検証済み(詳細は`open-cuda`のCLAUDE.md/PORTING.md
参照)。本リポジトリ側の実パリティ計算経路(`open_raid_z_core::vdev`)
への統合はまだ未着手——移植先で統合する場合は、まず`open-cuda`側の
`raid6_xor_parity`/`raid6_q_parity`カーネルのAPI契約(データレイアウト・
係数バッファ形式)を確認してから着手すること。

---

## 1. open-raid-z とは(30秒版)

**open-raid-z**は、ZFS(OpenZFS)の設計思想——パリティ分散ストライピング
(RAID-Z/Z2/Z3)・チェックサムによる自己修復・Copy-on-Write・スナップ
ショット/クローン——を、**OpenZFS自体には一切依存せず**Rustで一から
実装したストレージプールです。`orzctl`というCLIツールでプールを作成し、
**実際にOSへマウントできます**(Windows=WinFsp、Linux/macOS/Android=FUSE)。

独自のオンディスクフォーマットであり、実際のZFSとはオンディスク互換性が
ありません(移行はコピーベース、[MIGRATION.md](MIGRATION.md)参照)。
poem-cosmo-tauri/open-runoのようなREST/GraphQL APIサーバーではなく、
**ライブラリクレート + CLIバイナリ + (任意で)カーネルドライバ**という
形態のプロジェクトです。

| 分類 | 提供機能 |
|---|---|
| RAID | `Raid0`/`Raid1`(ミラー)/`Raid5`/`Raid6`(=`Z2`)/`Z2`/`Z3`。RAID10は`Raid1`ミラーグループの束ね |
| データ保全 | sha2チェックサムによる破損検知、Copy-on-Write、スナップショット/クローン(参照カウント管理) |
| 実マウント | Windows: WinFsp / Linux・macOS・Android: FUSE(`fuser`クレート、Androidは自前パッチフォーク使用) |
| 既存フォーマット連携 | FAT32/exFAT の読み書き+ext2/ext4 の読み取り相互運用(`foreign_fs` feature、純Rust実装でネイティブライブラリ不要) |
| GPU高速化(任意) | RAID-Z/Z2/Z3のガロア体パリティ計算をHLSL+D3D12/DirectMLでGPUオフロード(`gpu_accel` feature) |
| インストーラGUI | ディスク検出・zpool構成助言(`installer_core`、OS非依存ロジック) + Tauri 2 GUI(`open_runo_installer`) |
| 切断耐性・オフサイト退避(任意) | 書き込みWrite-Aheadジャーナル(`journal.rs`)+再接続時の自動復旧(ライブI/O非ブロッキング、`disaster_recovery.rs`)+切断直前セグメントのEmail/Googleドライブ/SFTP退避(`offsite_backup` feature)+圧縮のCPU/GPU/NPU抽象化(`accel.rs`)。ストレージプール専用ではなく、任意のデータをバックアップしたい他アプリからもライブラリとして呼べる汎用設計 |

## 2. 持っていくもの(ファイル一覧)

```
open-raid-z/
├── open_runo_zfs_source/
│   ├── open_raid_z_core/        ← 中核クレート(RAID・CoW・チェックサム・マウント・orzctl)
│   ├── zfs_accel_hlsl/          ← GPU高速化クレート(open_raid_z_coreのpath依存)
│   ├── open_runo_installer_core/← インストーラのOS非依存ロジック(単独crate)
│   ├── open_runo_installer/     ← Tauri 2 + TypeScriptデスクトップGUI(任意)
│   ├── wdk_driver/orzflt/       ← Windowsカーネルドライバ最小スケルトン(任意・実験的)
│   └── third_party/
│       └── fuser-0.17.0-android-patch/  ← Android向けfuserパッチフォーク(fuse_backend使用時のみ必要)
├── MIGRATION.md                 ← 既存ZFS/NTFS/ext4/他社RAIDからの移行手順
├── CLAUDE.md                    ← 開発ルール
└── PORTING.md                   ← 本ファイル
```

丸ごと移設する場合は`open_runo_zfs_source/`ごとコピーして、
`open_raid_z_core`ディレクトリで`cargo test --no-default-features`が
通れば移設成功(104テスト、下記4節参照)。ライブラリとして使う場合は
`open_raid_z_core`(+ 必要なら`zfs_accel_hlsl`)だけを取り出せます。

## 3. 依存の書き方(新プロジェクトの Cargo.toml)

```toml
[dependencies]
# 同一マシンにある場合(path依存)
open_raid_z_core = { path = "../open-raid-z/open_runo_zfs_source/open_raid_z_core" }

# GitHub公開後はgit依存でも可
# open_raid_z_core = { git = "https://github.com/aon-co-jp/open-raid-z" }

[features]
# CI・WinFsp SDK/dxc無し環境向け(デフォルトはwinfsp_backend+gpu_accel有効)
default = []
```

`open_raid_z_core`側のfeatureは呼び出し側のCargo.tomlで選択します:

- `winfsp_backend`(既定): Windows実マウント(WinFsp SDKが必要)
- `gpu_accel`(既定): GPUパリティ計算(`zfs_accel_hlsl`のGPU実装、dxcが必要)
- `fuse_backend`: Linux/macOS/Android実マウント(FUSE、Windows以外)
- `foreign_fs`: FAT32/exFAT読み書き+ext2/ext4読み取り(全OSで有効化可、ネイティブライブラリ不要)

WinFsp SDK・dxcを用意できない環境では
`open_raid_z_core = { path = "...", default-features = false, features = ["foreign_fs"] }`
のように無効化すればCPUフォールバックのみでビルド・テストできます。

## 4. 組み込みレシピ

### 4.1 プールの作成・マウントをライブラリとして呼び出す

```rust
use open_raid_z_core::vdev::{RaidLevel, RaidZVdev};
use open_raid_z_core::pool::Pool;

// 6台のブロックデバイス(またはファイルベースのモックデバイス)でZ2構成
let vdev = RaidZVdev::new(devices, RaidLevel::Z2, /* chunk_size */ 4096);
let pool = Pool::new(vdev, /* stripes */ 100_000, "tank")?;
// 実マウント(Windows): mount.rs の WinFsp 実装を経由
// 実マウント(Linux/macOS/Android): fuse_mount.rs の FUSE 実装を経由
```

具体的なAPI(`Pool`/`RaidZVdev`/`mount`/`fuse_mount`)の詳細は
`open_raid_z_core/src/lib.rs`のモジュール一覧を参照してください。

### 4.2 CLIとして使う(`orzctl`)

```sh
cargo build -p open_raid_z_core --bin orzctl --release
./target/release/orzctl create --level z2 --chunk-size 4096 --stripes 100000 \
  --dataset tank /dev/sdb /dev/sdc /dev/sdd /dev/sde /dev/sdf /dev/sdg
./target/release/orzctl mount  --level z2 --chunk-size 4096 --stripes 100000 \
  --mountpoint /mnt/tank /dev/sdb /dev/sdc /dev/sdd /dev/sde /dev/sdf /dev/sdg
```

Windowsではディスク指定を`\\.\PhysicalDriveN`形式にします。

### 4.3 既存FAT32/exFAT/ext2/ext4ボリュームとの相互運用だけを使う

```toml
open_raid_z_core = { path = "...", default-features = false, features = ["foreign_fs"] }
```

```sh
orzctl foreign ls /dev/sdb1
orzctl foreign --format exfat mount /dev/sdc1 /mnt/old_exfat
orzctl foreign --format ext4  ls   /dev/sdd1 /home        # ext2/ext4は読み取り専用
orzctl foreign --format ext4  mount /dev/sdd1 /mnt/old_ext4  # 読み取り専用(RO)マウント
```

`foreign_fs`は`fatfs`/`fscommon`/`hadris-fat`/`ext4-view`という純Rust
クレートのみに依存し、追加のネイティブライブラリを要しません。
ext2/ext4は読み取り専用です(書き込み対応の成熟した純Rust実装が無いため。
`put`等の書き込み系操作は明示的にエラーを返し、FUSEマウントも`RO`で
行われます)。

### 4.4 GPU高速化なしのCPUのみでRAID-Z演算を使う

```toml
open_raid_z_core = { path = "...", default-features = false }
zfs_accel_hlsl = { path = "...", default-features = false }
```

`gpu_accel`を無効化すると`zfs_accel_hlsl`は純Rustのガロア体演算
(`galois.rs`/`gf_matrix.rs`)にフォールバックし、WinFsp SDK・dxc・
Windows SDKいずれも不要になります(CI環境向け、下記5節の163テストは
すべてこの構成で計測)。

### 4.5 インストーラGUI(Tauri)を移設する場合

`open_runo_installer_core`(OS非依存ロジック)と
`open_runo_installer`(Tauri 2 + TypeScript GUI)はセットで移設します。
`installer_core`はTauriに依存しないため、GUIを持たないCLIツールへも
単独で組み込み可能です。

```toml
open_runo_installer_core = { path = "../open-raid-z/open_runo_zfs_source/open_runo_installer_core" }
```

### 4.6 切断耐性ジャーナル・オフサイト退避・自動復帰だけを使う(他アプリからの利用も想定、2026-07-25追加)

```toml
open_raid_z_core = { path = "...", default-features = false, features = ["offsite_backup"] }
```

```rust
use open_raid_z_core::offsite_backup::{
    OffsiteBackupTarget, SftpBackupTarget, SftpBackupTargetConfig,
};

let target = SftpBackupTarget::new(SftpBackupTargetConfig {
    host: "backup.example.com".to_string(),
    port: 22,
    username: "raidz".to_string(),
    password_env: Some("RAIDZ_SFTP_PASSWORD".to_string()), // 値は環境変数から
    remote_backup_dir: "backup".to_string(),
});
target.ensure_ready()?;                                  // 初回: リモートフォルダ確認/作成
target.upload_segment("00000000000000000001.entry.gz", &journal_bytes)?; // 切断時
// 再接続後の自動復帰:
for label in target.list_segments()? {
    let data = target.download_segment(&label)?;
    // ローカルへ反映...
    target.delete_segment(&label)?;
}
```

`EmailBackupTarget`/`GoogleDriveBackupTarget`も同じ`OffsiteBackupTarget`
トレイトを実装しているため差し替え可能(Emailは送信専用、
`list_segments`/`download_segment`は非対応で`OffsiteBackupFailed`を返す
設計——できないことを`NotImplemented`ではなく明示的なエラーで正直に返す)。
**このリポジトリはストレージプール専用の機能として作っていない**——
`journal.rs`/`disaster_recovery.rs`/`offsite_backup.rs`/`accel.rs`は
`Pool`型に依存しない独立モジュールのため、`open-easy-web`のような
他アプリが「切断に強いバックアップ機能」を個別実装せずこのクレートへの
path依存だけで再利用できる(「分身の術」——1つの共有実装を複数アプリが
個別インストール無しで呼び出す既存パターンと同じ思想)。

**移植時の実装上の注意(実際に踏んだ罠)**:
- `russh_sftp::client::SftpSession::write()`(高レベル便利関数)は内部で
  `AsyncWriteExt::write_all`のみ呼び、書き込み確認応答の完了待ち・
  SSH_FXP_CLOSE送信を行わずに返る。直後に同じファイルを再オープンして
  読み取ると空データが返ることがある(実際にテストで再現・修正した罠)。
  書き込み完了を保証したい場合は`open_with_flags`+`write_all`+
  `AsyncWriteExt::shutdown`(flush+クローズの完了待ち)を明示的に呼ぶこと。
- SMTPサーバーのモック実装で認証方式を限定的にしか実装していない場合、
  `lettre`クレートは既定で`Mechanism::Plain`を`Mechanism::Login`より
  優先して選ぶ(`DEFAULT_MECHANISMS = [Plain, Login]`)。サーバーが
  EHLO応答でPLAIN/LOGIN両方を広告するとPLAINが選ばれ、LOGINしか
  実装していないモックでは「unrecognized command」になる。テスト用
  モックサーバーは実装済みのメカニズムだけを広告すること。

## 5. 動作確認

```sh
cd open_runo_zfs_source/open_raid_z_core
cargo test --no-default-features                        # 108テスト(2026-07-25実測)
cargo test --no-default-features --features offsite_backup  # 111テスト(オフサイト退避モック結合テスト込み)

cd ../zfs_accel_hlsl
cargo test --no-default-features   # 32テスト(CPUフォールバック)

cd ../open_runo_installer_core
cargo test                          # 30テスト
```

3クレート合計 **170テストpassed、failed 0**(2026-07-25実測、
WinFsp SDK/dxc/Windows SDK不要の構成)。`open_raid_z_core`に
`--features foreign_fs`を加えるとext2/ext4読み取りブリッジの統合テストが
加わり、Windows実測112、Linux(WSL2、`fuse_backend,foreign_fs`)で115に
なる。`--features offsite_backup`を加えるとEmail/Googleドライブ/SFTPの
モック結合テスト3件が加わり111になる(実クラウドアカウント・実SMTP・
実VPSへは接続せず、ローカルの偽サーバーのみで検証)。`default`feature
(実マウント+GPU高速化)を有効にした構成はWindows実機+WinFsp SDK+dxcが
必要なため別途確認してください。

## 6. データのお引越し(既存環境から)

既存のZFS(OpenZFS)・NTFS・ext4・他社製RAIDから`open-raid-z`へは、
**オンディスクフォーマットが異なるため直接読み込みできません**。
必ず「①既存フォーマットから読み出し可能な状態にする →
②`orzctl`で作成・マウント済みのプールへ通常のファイルコピー
(`rsync`/`robocopy`等)」という手順になります。詳しい移行方式の選び方
(FAT32/exFAT/NTFS/ext4/OpenZFS/他社RAID別)・コマンド例は
[MIGRATION.md](MIGRATION.md)を参照してください。

## 7. 命名規約(お引越し先でも守ること)

- クレート名: `open_raid_z_core` / `zfs_accel_hlsl` / `open_runo_installer_core`(いずれもスネークケース)
- CLIバイナリ名: `orzctl`
- Rustパス: `open_raid_z_core::*`
- カーネルドライバ: `orzflt`(`wdk_driver/orzflt/`)

## 8. 詳細ドキュメント

[README.md](README.md)(構成一覧・feature一覧) /
[MIGRATION.md](MIGRATION.md)(移行手順) /
[CLAUDE.md](CLAUDE.md)(開発ルール・このエコシステムの技術方針の正本) /
[CHAT_HANDOFF.md](CHAT_HANDOFF.md)(開発履歴) /
`open_runo_zfs_source/open_raid_z_core/contrib/systemd/MULTIPLATFORM_ROADMAP.md`
(マルチOS対応ロードマップ)。

## 9. 移植・拡張時の注意

他プロジェクトへ移植・拡張する際、依存クレートの現状(バージョン・
メンテナンス状況)や仕様の詳細で判断に迷う場合は、学習データからの
推測だけに頼らず、実際に検索(日本語・英語の両方のGoogle検索、および
GitHub上の実装状況調査)して裏付けを取ってから技術選定を行うことを
推奨する。

**パフォーマンス・並行処理**: このリポジトリ自体はCPU律速な処理
(Galois体演算によるパリティ計算・チェックサム検証等)が中心のため、
`zfs_accel_hlsl`のGPUオフロード(HLSL/D3D12)に加え、CPUフォールバック
経路でも`rayon`等によるデータ並列化の余地がないか確認する価値がある。
移植先で本エコシステムの他リポジトリ(tokio非同期中心)と組み合わせる
場合は、CPU律速な処理を非同期ランタイムの実行スレッドで直接ブロッキング
実行しない(`tokio::task::spawn_blocking`経由で呼び出す)よう注意する。

**最先端追従の方針(2026-07-23追記)**: 移植先で技術選定に迷う場合の
日英Web検索は上記の通り必須だが、検索結果CockroachDB/TiKV等の最先端の
実運用システムが既に対応済みと判明した設計ギャップが見つかった場合、
「今のところは大丈夫」という報告に留めず、確認を求めず自動でそのまま
実装に着手すること(ユーザー指示、2026-07-23、詳細は`CLAUDE.md`同日
エントリ参照)。移植作業自体がこの技術的ギャップの発見・解消の好機
であることが多い。

**移植可能な実装パターン一覧(2026-07-23、この方針に基づき新規実装
したもの)**:
- **未実装拡張点の安全なフォールバックパターン**: 将来対応予定の
  ハードウェア/バックエンドを`enum`で先に定義し、未実装のものが
  選ばれてもpanicせず既定実装へ安全にフォールバックしつつ
  `tracing::warn!`で可視化する。実装は
  [open-web-server-wire::accel](https://github.com/aon-co-jp/open-web-server/blob/main/crates/open-web-server-wire/src/accel.rs)
  (`AccelBackend::{Cpu,Gpu,Npu,HardwareAccelerator}`)参照。
- **RFC 6298/9002準拠のSRTT/RTTVAR EWMAによるネットワーク品質推定**:
  [RS-SmartTCP](https://github.com/aon-co-jp/RS-SmartTCP)参照
  (O(1)更新、TCP/QUICと同じ枯れたアルゴリズム)。
- **行単位デルタマージによるHTAP列キャッシュ**(TiFlash Delta Tree
  方式): `aruaru-db`の`aruaru-query::olap::OlapCache`参照
  (`arrow::compute::filter_record_batch`+`concat_batches`)。
- **Multi-Raft(Range単位の独立合意グループ)**: `aruaru-db`の
  `aruaru-dist::multi_raft::MultiRaftCluster`参照。
- **HLSL cbufferの配列パディングの罠(2026-07-23、`open-cuda`で実際に
  踏んだバグ、DirectX/HLSLを使う移植先すべてに該当)**: `cbuffer`内で
  `uint key[8]`のようなスカラー配列を宣言すると、**各要素が16バイト
  境界へパディングされる**(`float weights[3]`が3×16=48バイトを占める、
  というよく知られたHLSLの罠)。`SetComputeRoot32BitConstant`で
  隙間なく詰めたdword列を渡す設計と組み合わせると、HLSL側が読む
  バイトオフセットとズレ、値が実質ゼロになる——GPU暗号化カーネルの
  実装で「出力が暗号化されず平文のまま返る」という形で発覚した
  (`open-cuda`側`opencuda-directx`、コミット`ec6acf1`)。**回避策**:
  cbuffer内では配列宣言を避け、`key0`〜`key7`のような個別スカラー
  フィールドとして宣言する(密なレイアウトになりRust/C++側の詰め込みと
  一致する)。DirectX 12 Compute Shaderを使うあらゆる移植先で
  再発しうる罠として記録。
- **NVMe RAID6のGPUパリティアクセラレータ構想(2026-07-30追記、
  未実装・構想メモ)**: RAID6のパリティ計算(XOR/Reed-Solomon)を
  `open-directx`/`open-cuda`のVulkan Compute経由でGPUオフロードする
  ことで、NVMe SSD 4〜8枚構成でのランダムアクセス低速化
  (Read-Modify-Writeのパリティ書き込みペナルティ)を解消するという
  ユーザー要望。クロスプラットフォーム(Windows/Linux/macOS/Android、
  iOS/iPadOSはMoltenVK経由)・クロスベンダー(NVIDIA/AMD/Intel)対応が
  要件。Vulkanベースの`open-directx`は元々この特性(プラットフォーム
  非依存・ベンダー非依存)を持つため、既存の設計方針とは整合する。
  詳細・次回の着手候補は`CLAUDE.md`の2026-07-30付HANDOFFエントリ、
  および`README.md`の該当節を参照。ZFS(RAID-Z2)+高速SLOG(ZIL)や
  ハードウェアRAIDカードのWrite-Backキャッシュ化も、GPUアクセラレータ
  導入と並行して検討すべき代替/補完策としてユーザーから提示されている
  (詳細は同HANDOFFエントリ)。
- **「どこからでも始められる」相互参照の原則(2026-07-23再確認)**:
  このエコシステムの各リポジトリのCLAUDE.mdは、必ず「関連プロジェクト」
  節でopen-raid-z(正本)への参照を持ち、open-raid-z側も「エコシステム
  全体マップ」節で全リポジトリへの入口を提供する。新しい技術的発見
  (今回のHLSL cbufferの罠のような、単一リポジトリに閉じない教訓)は、
  発見元のリポジトリだけでなく正本(open-raid-z)へも必ず記録すること
  ——これにより、どのリポジトリのセッションから作業を再開しても、
  正本を辿れば全体の最新状況・教訓に到達できる状態を保つ。

## API 方針: REST 全廃・gRPC / Connect へ (2026-11-04)

### 日本語
- **REST は全廃する。新しい API は REST で作らない。** ブラウザや `curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`、本文は JSON)、サービス間は **gRPC / gRPC-web**(RPoem の管理API `open_runo.admin.v1.Admin` と同じ流儀)。ストリーミングは、必要になってから。
- **既存の REST は、触るときに順に移す。** 移したら旧 REST の経路は消す。移行が終わるまで残るが、**新規には追加しない**。
- **JSON は RJSON に統一**する(読み込みは `from_str_secure` / `parse_secure` でサイズ・深さ・重複キーの上限つき、書き出しは `rjson::fast`)。ブラウザの WASM に `prost` は入れない(サイズが増えるため)。
- **例外(自分たちの API ではなく、相手の規格が決めているもの)**: ACME、OAuth/OIDC のコールバック、第三者(GitHub など)からの Webhook、ヘルスチェック、静的ファイル配信、OTLP など。これらは規格どおりの HTTP を受ける。
- 参考実装: `RPoem`(`open_runo.admin.v1.Admin`)、`open-easy-web`(`server/src/connect.rs`、`proto/open_easy_web/admin/v1/admin.proto`)。
- ※ このリポジトリのコードが既に方針どおりかどうかは、各リポジトリの現状による。この節は方針の記録であり、コードの変更を意味しない。

### English
- **REST is being abolished. New APIs are not built as REST.** APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`, JSON body); service-to-service calls use **gRPC / gRPC-web** (the same style as RPoem's admin API `open_runo.admin.v1.Admin`). Streaming only when it is actually needed.
- **Existing REST endpoints are migrated one by one, when they are touched.** The old REST route is removed once migrated. Until migration is finished they remain, but **no new ones are added**.
- **JSON is unified on RJSON**: reading with `from_str_secure` / `parse_secure` (size, depth and duplicate-key limits), writing with `rjson::fast`. `prost` is not put into browser WASM (it would grow the binary).
- **Exceptions (shapes dictated by someone else's standard, not our own API)**: ACME, OAuth/OIDC callbacks, webhooks from third parties (e.g. GitHub), health checks, static file serving, OTLP, and so on. These accept plain HTTP as the standard requires.
- Reference implementations: `RPoem` (`open_runo.admin.v1.Admin`) and `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Note: whether the code in a given repository already follows this policy depends on that repository. This section records the policy; it does not mean the code has been changed.

### Deutsch (KI-Übersetzung, redaktionell überarbeitet; noch nicht von Muttersprachlern geprüft)
- **REST wird vollständig abgeschafft; neue APIs entstehen nicht mehr als REST.** APIs, die aus dem Browser oder per `curl` aufgerufen werden, verwenden **unäre Connect-Aufrufe** (`POST /<Paket>.<Service>/<Methode>`, `content-type: application/json`, JSON-Body). Zwischen Diensten kommen **gRPC bzw. gRPC-web** zum Einsatz, im selben Stil wie die Admin-API von RPoem (`open_runo.admin.v1.Admin`). Streaming wird erst ergänzt, wenn es tatsächlich gebraucht wird.
- **Bestehende REST-Endpunkte werden schrittweise umgestellt, und zwar immer dann, wenn man ohnehin an ihnen arbeitet.** Sobald ein Endpunkt umgestellt ist, wird die alte REST-Route entfernt. Bis zum Abschluss der Migration bleiben die übrigen bestehen, es werden aber **keine neuen mehr hinzugefügt**.
- **JSON wird einheitlich über RJSON verarbeitet**: Gelesen wird mit `from_str_secure` bzw. `parse_secure` (mit Obergrenzen für Größe, Verschachtelungstiefe und doppelte Schlüssel), geschrieben mit `rjson::fast`. `prost` wird nicht in das Browser-WASM aufgenommen, da es die Datei vergrößern würde.
- **Ausnahmen (Schnittstellen, deren Form ein fremder Standard vorgibt und die nicht zu unserer eigenen API gehören)**: ACME, OAuth/OIDC-Callbacks, Webhooks von Drittanbietern (z. B. GitHub), Health-Checks, die Auslieferung statischer Dateien, OTLP und Ähnliches. Diese nehmen, wie vom jeweiligen Standard verlangt, gewöhnliches HTTP entgegen.
- Referenzimplementierungen: `RPoem` (`open_runo.admin.v1.Admin`) und `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Hinweis: Ob der Code eines einzelnen Repositorys diese Richtlinie bereits erfüllt, hängt vom jeweiligen Repository ab. Dieser Abschnitt dokumentiert lediglich die Richtlinie; er besagt nicht, dass der Code schon angepasst wurde.

### Русский (перевод выполнен с помощью ИИ и отредактирован; носителями языка пока не проверен)
- **От REST мы полностью отказываемся; новые API больше не создаются в стиле REST.** API, к которым обращаются из браузера или через `curl`, используют **унарные вызовы Connect** (`POST /<пакет>.<Service>/<Method>`, `content-type: application/json`, тело запроса — JSON). Для взаимодействия между сервисами применяются **gRPC и gRPC-web** — в том же стиле, что и административный API RPoem (`open_runo.admin.v1.Admin`). Потоковая передача данных добавляется лишь тогда, когда в ней действительно возникает необходимость.
- **Существующие REST-эндпоинты переводятся поэтапно — по мере того, как с ними приходится работать.** После перевода старый REST-маршрут удаляется. Пока миграция не завершена, оставшиеся эндпоинты сохраняются, но **новые не добавляются**.
- **Работа с JSON унифицирована на основе RJSON**: чтение — через `from_str_secure` или `parse_secure` (с ограничениями на размер, глубину вложенности и повторяющиеся ключи), запись — через `rjson::fast`. `prost` в браузерный WASM не включается, поскольку это увеличило бы размер файла.
- **Исключения (интерфейсы, форму которых определяет чужой стандарт, а не наш собственный API)**: ACME, обратные вызовы OAuth/OIDC, вебхуки сторонних сервисов (например, GitHub), проверки работоспособности, раздача статических файлов, OTLP и тому подобное. Такие интерфейсы принимают обычный HTTP, как того требует соответствующий стандарт.
- Эталонные реализации: `RPoem` (`open_runo.admin.v1.Admin`) и `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Примечание: соответствует ли код конкретного репозитория этой политике, зависит от самого репозитория. Данный раздел лишь фиксирует политику и не означает, что код уже изменён.

## API 方針の補足: 用語の整理と使い分け (2026-11-04)

### 日本語
**1つに統一するものではなく、別の層の話です。** 「REST の代わり」になるのは Connect・gRPC・GraphQL だけで、WASM は画面を作る技術です。

| 用語 | 何か | REST の代わりか |
|---|---|---|
| REST | URL と HTTP メソッドで操作を表す API の作り方 | 全廃する側 |
| **Connect** | `POST /サービス名/メソッド名` に JSON を送る形式。`curl` でもブラウザの `fetch` でも呼べる | はい(**採用**) |
| **gRPC** | 同じ「サービス/メソッド」の考え方を、バイナリ(protobuf)と HTTP/2 で行う形式。速く、ストリーミングも得意 | はい(**サービス同士に採用**) |
| gRPC-web | gRPC のブラウザ向けの変形版 | はい(必要なら) |
| GraphQL | 欲しい項目を問い合わせる形式 | 一部だけ(**問い合わせ(読み取り)専用**) |
| WASM | Rust をブラウザの中で動かす仕組み | いいえ(画面を作る技術) |

- **ブラウザの画面や `curl` から呼ぶ API は Connect**(POST、JSON を RJSON で読み書き)。ブラウザの WASM は素の gRPC を話せず、Connect なら `fetch` のままで、`prost` を足さずに済む(画面のサイズも増えない)。
- **サービス同士の通信(サーバー間、重い処理、ストリーミング)は gRPC。** 多くは Connect で足りるので、ストリーミングが必要になった所だけ gRPC に上げる。
- **GraphQL は、まとめて問い合わせたいときの読み取り専用。** 書き込み(操作)には使わない。
- **WASM は画面を作る技術として、そのまま使う。** 画面から呼ぶ API が Connect になっただけ。
- 外部の規格が形を決めるもの(ACME、OAuth のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)は、規格どおりの HTTP のまま。
- **迷ったら Connect。**

### English
**These are not alternatives to unify; they sit at different layers.** Only Connect, gRPC and GraphQL can replace REST; WASM is a way to build the UI.

| Term | What it is | Replaces REST? |
|---|---|---|
| REST | API style that expresses operations through URLs and HTTP methods | The thing being abolished |
| **Connect** | `POST /Service/Method` with a JSON body; callable from `curl` and from a browser `fetch` | Yes (**adopted**) |
| **gRPC** | The same service/method idea over binary (protobuf) and HTTP/2; fast, good at streaming | Yes (**for service-to-service**) |
| gRPC-web | A browser-friendly variant of gRPC | Yes (if needed) |
| GraphQL | A query language: ask for exactly the fields you want | Partly (**read-only queries**) |
| WASM | Runs Rust inside the browser | No (a UI technology) |

- **APIs called from browser screens or `curl` use Connect** (POST, JSON read and written with RJSON). Browser WASM cannot speak plain gRPC; with Connect it stays a `fetch`, and `prost` is not needed (the binary does not grow).
- **Service-to-service calls (server to server, heavy work, streaming) use gRPC.** Connect is enough in most places; move a call to gRPC only where streaming is actually needed.
- **GraphQL is read-only**, for queries that gather several pieces of data. It is not used for writes (operations).
- **WASM stays as the way to build the UI.** The API it calls simply became Connect.
- Interfaces whose shape an outside standard dictates (ACME, OAuth callbacks, third-party webhooks, health checks, static files, OTLP) stay plain HTTP.
- **When in doubt, use Connect.**

### Deutsch (KI-Übersetzung, sprachlich überarbeitet; noch nicht von Muttersprachlern geprüft)
**Es geht nicht darum, eine einzige Technik auszuwählen – die Begriffe liegen auf unterschiedlichen Ebenen.** Als Ersatz für REST kommen nur Connect, gRPC und GraphQL in Frage; WASM dagegen ist eine Technik, mit der die Benutzeroberfläche gebaut wird.

| Begriff | Was ist das? | Ersatz für REST? |
|---|---|---|
| REST | Ein API-Stil, bei dem Operationen über URLs und HTTP-Methoden ausgedrückt werden | wird abgeschafft |
| **Connect** | `POST /Dienst/Methode` mit JSON im Body; aufrufbar mit `curl` ebenso wie mit `fetch` im Browser | ja (**gewählt**) |
| **gRPC** | Dasselbe Prinzip aus Dienst und Methode, aber über binäres protobuf und HTTP/2; schnell und gut für Streaming geeignet | ja (**zwischen Diensten**) |
| gRPC-web | Eine für den Browser angepasste Variante von gRPC | ja (bei Bedarf) |
| GraphQL | Abfragesprache, mit der man genau die benötigten Felder anfordert | teilweise (**nur für lesende Abfragen**) |
| WASM | Führt Rust-Code direkt im Browser aus | nein (Technik für die Oberfläche) |

- **APIs, die von Browseroberflächen oder per `curl` aufgerufen werden, verwenden Connect** (POST; JSON wird mit RJSON gelesen und geschrieben). WASM im Browser kann kein reines gRPC sprechen. Mit Connect bleibt es bei einem gewöhnlichen `fetch`, und `prost` ist nicht nötig – die WASM-Datei wird dadurch nicht größer.
- **Für die Kommunikation zwischen Diensten (Server zu Server, rechenintensive Aufgaben, Streaming) wird gRPC eingesetzt.** In den meisten Fällen reicht Connect aus; auf gRPC wird nur dort umgestellt, wo Streaming tatsächlich gebraucht wird.
- **GraphQL dient ausschließlich lesenden Abfragen**, wenn mehrere Informationen gebündelt abgefragt werden sollen. Für Schreibzugriffe (Operationen) wird es nicht verwendet.
- **WASM bleibt die Technik für die Oberfläche.** Geändert hat sich lediglich, dass die aufgerufene API nun auf Connect beruht.
- Schnittstellen, deren Form durch einen externen Standard festgelegt ist (ACME, OAuth-Callbacks, Webhooks von Drittanbietern, Health-Checks, statische Dateien, OTLP), bleiben gewöhnliches HTTP.
- **Im Zweifel: Connect.**

### Русский (перевод выполнен с помощью ИИ и литературно отредактирован; носителями языка пока не проверен)
**Это не варианты, из которых нужно выбрать один, а технологии разных уровней.** Заменить REST могут только Connect, gRPC и GraphQL; WASM же — это способ создания пользовательского интерфейса.

| Термин | Что это | Заменяет REST? |
|---|---|---|
| REST | Стиль построения API, при котором операции выражаются через URL и HTTP-методы | отменяется |
| **Connect** | `POST /Сервис/Метод` с телом в формате JSON; вызывается как из `curl`, так и из браузерного `fetch` | да (**выбран**) |
| **gRPC** | Тот же принцип «сервис — метод», но поверх двоичного формата protobuf и HTTP/2; работает быстро и хорошо подходит для потоковой передачи | да (**для связи между сервисами**) |
| gRPC-web | Адаптированный для браузера вариант gRPC | да (при необходимости) |
| GraphQL | Язык запросов: клиент запрашивает ровно те поля, которые ему нужны | частично (**только запросы на чтение**) |
| WASM | Позволяет выполнять код на Rust прямо в браузере | нет (технология для интерфейса) |

- **API, которые вызываются из браузерных интерфейсов или через `curl`, строятся на Connect** (POST; JSON читается и записывается через RJSON). Браузерный WASM не умеет работать с «чистым» gRPC. С Connect достаточно обычного `fetch`, а `prost` не требуется — размер WASM-файла не увеличивается.
- **Для обмена между сервисами (сервер — сервер, ресурсоёмкие задачи, потоковая передача) применяется gRPC.** В большинстве случаев достаточно Connect; на gRPC переходят только там, где потоковая передача действительно необходима.
- **GraphQL используется только для чтения**, когда нужно получить сразу несколько связанных данных. Для записи (операций) он не применяется.
- **WASM по-прежнему остаётся технологией для интерфейса.** Изменилось лишь то, что вызываемый им API теперь построен на Connect.
- Интерфейсы, форма которых задана внешним стандартом (ACME, обратные вызовы OAuth, вебхуки сторонних сервисов, проверки работоспособности, статические файлы, OTLP), остаются обычным HTTP.
- **Если есть сомнения — выбирайте Connect.**

## 2026-11-08 本番(VPS)反映: /api/status・/api/create → Connect
- `bb31771` のバイナリをWSL(Ubuntu-24.04, glibc 2.39)でビルドし、VPSの `web/target/release/open-raid-z-web` と入れ替え(旧は `.before-connect-20261108c`)。VPSのクローンの未コミット変更4件は触っていない。
- 実測: Status=200(公開・読み取り専用)、CreatePool 無認証=401、旧 `/api/status`=404、`/healthz`=200、`easy-web.tokyo/open-raid-z/` は白画面にならず状態が表示される。1・2回目は検証条件の誤り(Statusは公開、CreatePoolは本文検証が先)で自動ロールバックし、3回目で確定。
- *Deployed bb31771 binary on the VPS; Status 200 (public), CreatePool unauth 401, old route 404, UI renders.*

## 2026-11-15 別アカウントでの再開用メモ(依存更新・Rust化)
**日本語**: (1) `open_raid_z_core`の依存を更新して push 済み(`0dd19d4`): thiserror 2 / sha2 0.11 / hadris-fat 2.5 / ext4-view 1 / russh 0.65 / russh-sftp 3 / fuser 0.18。**bincode は 1.3 のまま**(3.0.0 は意図的にコンパイル不可。置き換え候補 postcard 等は未検討、version-control の例外台帳へ「更新不可」登録が妥当)。(2) `fuser`のAndroid版は新リポジトリ[`fuser-android`](https://github.com/aon-co-jp/fuser-android)(fuser 0.18.0ベース、`cargo check --target aarch64-linux-android`成功・実機未検証)へ移し、`third_party/fuser-0.17.0-android-patch`は削除済み。(3) インストーラー画面はRust(Leptos)版の新リポジトリ[`open-raid-z-installer`](https://github.com/aon-co-jp/open-raid-z-installer)へ移した。**旧TypeScript版`open_runo_zfs_source/open_runo_installer`は、通し試験(実ウィンドウ・MSI/NSISのインストール/アンインストール)が済むまで削除しない**(ユーザー指示)。
**再開用メッセージ(そのまま貼り付け)**: 「`F:\open-raid-z-installer`の`CLAUDE.md`の再開用メッセージに従い、`cargo tauri build`→実ウィンドウとMSI/NSISの通し試験を行い、全て通ったら`F:\open-raid-z`の旧`open_runo_zfs_source/open_runo_installer`を削除してpushし、結果を正直に報告して。失敗が残るなら削除しない。」
**English**: (1) `open_raid_z_core` dependencies updated and pushed (`0dd19d4`): thiserror 2 / sha2 0.11 / hadris-fat 2.5 / ext4-view 1 / russh 0.65 / russh-sftp 3 / fuser 0.18. **bincode stays at 1.3** (3.0.0 deliberately fails to compile; replacements such as postcard are unevaluated; register it as "cannot update" in the version-control exception ledger). (2) The Android `fuser` fork moved to the new repo [`fuser-android`](https://github.com/aon-co-jp/fuser-android) (fuser 0.18.0 based; `cargo check --target aarch64-linux-android` passes, not verified on a device); `third_party/fuser-0.17.0-android-patch` was removed. (3) The installer UI now lives in the new Rust (Leptos) repo [`open-raid-z-installer`](https://github.com/aon-co-jp/open-raid-z-installer). **The old TypeScript `open_runo_zfs_source/open_runo_installer` must not be deleted until the end-to-end tests (real window, MSI/NSIS install/uninstall) pass** (user instruction).
**Resume message (paste as is)**: "Follow the resume message in `F:\open-raid-z-installer\CLAUDE.md`: run `cargo tauri build`, do the real-window and MSI/NSIS install/uninstall tests, and if all pass delete the old `open_runo_zfs_source/open_runo_installer` in `F:\open-raid-z`, push, and report honestly. If failures remain, do not delete."

## 2026-11-17 更新: 通し試験の結果と再開用メッセージ / Update: end-to-end test results and resume message
**日本語**: 通し試験(NSISセットアップ、ユーザー単位・UAC不要): 静かなインストール→起動→アンインストールが成功(終了コード0、アンインストール後にフォルダ消滅)。実ウィンドウで「対応状況」ボタンの開閉・実データ表示・ページ最下部まで到達を確認。1600x1200/1000x1300/700x1100で表示を確認。**横スクロールバーはヘッダーの折り返し不足が原因**で、`ui/styles.css`の`.app_header`と`.header_actions`に`flex-wrap: wrap`を追加して解消(直した版をビルド→インストール→目視で消えたことを確認→アンインストール)。**未実施**: MSIのインストール/アンインストール(MSIは全ユーザー用でUAC昇格が必要、Claudeは昇格できない。ユーザーが管理者で実行する)、非管理者では物理ディスクが列挙されないため管理者実行時の実ディスク表示、文字サイズ変更、主要ボタンの「下部固定」(この画面は縦スクロール構成で固定ボタン無し、仕様として許容するか要判断)。**旧TypeScript版`open_runo_zfs_source/open_runo_installer`は未削除**(MSI未試験のため。MSIも通ったら削除してpush)。
**再開用メッセージ(そのまま貼り付け)**: 「`F:\open-raid-z-installer`で、MSI(`F:db-target\oritaurieleaseundle\msi\`、無ければ`src-tauri`で`cargo tauri build`)を管理者権限でインストール→起動→アンインストールして結果を確認し、管理者実行でのディスク一覧も確認して。全て通ったら`F:\open-raid-z`の旧`open_runo_zfs_source/open_runo_installer`を削除してpushし、`F:uno`の`PORTING.md`の該当記述を更新して。通らない項目があれば削除せず原因を報告して。」
**English**: End-to-end results (NSIS setup, per-user, no UAC): silent install, launch and uninstall succeeded (exit code 0; the folder is gone afterwards). In the real window the "Compatibility" panel opens and closes, shows real data, and the page bottom is reachable; checked at 1600x1200 / 1000x1300 / 700x1100. **The horizontal scrollbar was caused by the header not wrapping**; fixed by adding `flex-wrap: wrap` to `.app_header` and `.header_actions` in `ui/styles.css` (rebuilt, installed, visually confirmed gone, uninstalled). **Not done**: MSI install/uninstall (the MSI is per-machine and needs UAC elevation, which Claude cannot do; the user must run it as administrator), the real-disk list when run as administrator (non-elevated runs enumerate no physical disks), font-size changes, and "pinned bottom button" (this UI scrolls vertically and has no pinned button; decide whether that is acceptable). **The old TypeScript `open_runo_zfs_source/open_runo_installer` is NOT deleted** (the MSI is untested; delete and push once it passes).
**Resume message (paste as is)**: "In `F:\open-raid-z-installer`, install the MSI (`F:db-target\oritaurieleaseundle\msi\`, or run `cargo tauri build` in `src-tauri` if missing) as administrator, launch, uninstall and check the result, and also check the disk list when run as administrator. If everything passes, delete the old `open_runo_zfs_source/open_runo_installer` in `F:\open-raid-z`, push, and update the matching entry in `F:uno`'s `PORTING.md`. If anything fails, do not delete and report the cause."

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.

## 2026-12-05 Windows インストーラー / Windows installer

**日本語**: 最新リリースに Windows 用 `.exe` インストーラー(x64、未署名)と SHA-256 を添付し、一時フォルダーへのインストールとアンインストールを確認しました。今後のタグはリリースの CI が作ります(ARM64 版は CI のビルドのみ確認)。同じ AppId(製品識別子)を保つので、新しい版を入れると旧版はその場で置き換わります。アンインストールは `{app}` フォルダーごと消さず、利用者のデータと設定を残します。

**English**: A Windows `.exe` installer (x64, unsigned) with SHA-256 is attached to the latest release; install and uninstall into a temporary folder were verified. Future tags build it in the release CI (ARM64 was only build-checked). The AppId (product id) is stable, so installing a newer version replaces the old one in place. Uninstall no longer deletes the whole app folder, so user data and settings are kept.

## SFTP 一時退避の russh 置き換え / SFTP offsite backup off russh (2026-12-10)

**日本語**: `open_raid_z_core` の SFTP 一時退避(`offsite_backup` 機能)を、russh/russh-sftp(+tokio・async-trait)から、外部依存なしの自前 SSH クライアント [rstd-ssh](https://github.com/aon-co-jp/RStd)(同期 API)へ置き換えました。鍵交換はポスト量子の mlkem768x25519-sha256 を優先し、相手が未対応なら curve25519-sha256 になります。パスワード認証、`known_hosts_path` による TOFU のホスト鍵検証(既存ファイルの形式はそのまま使える)、`known_hosts_path` 未設定時の動作(検証なし、警告ログを出す)は従来どおりです。書き込みは CLOSE の応答まで待ってから戻ります。本体の依存から russh と tokio は消えました。試験用の偽 SFTP サーバーだけは russh の server 側を dev-dependency として残しています(独立した実装どうしの相互確認を兼ねる)。実測: `cargo test --features offsite_backup` が全件合格(SFTP 結合試験4件を含む)。

**English**: The SFTP offsite backup in `open_raid_z_core` (`offsite_backup` feature) moved from russh/russh-sftp (+tokio, async-trait) to our dependency-free [rstd-ssh](https://github.com/aon-co-jp/RStd) (synchronous API). Key exchange prefers post-quantum mlkem768x25519-sha256 and falls back to curve25519-sha256. Password auth, TOFU host-key checking via `known_hosts_path` (existing files keep working) and the behaviour without `known_hosts_path` (no check, now with a warning log) are unchanged. Writes return only after the CLOSE reply. russh and tokio are gone from the library's dependencies; only the fake SFTP test server still uses russh's server side as a dev-dependency (which also cross-checks two independent implementations). Measured: `cargo test --features offsite_backup` passes in full, including the 4 SFTP integration tests.

## 2026-12-11 SFTP 退避先のホスト鍵は常に確認 / SFTP backup host keys are always checked
**日本語**: これまで `known_hosts_path` を設定しないと、SFTP 退避先のホスト鍵を確認せずに全部受け入れていた。今後は未設定でも、環境変数 `OPEN_RAID_Z_SFTP_KNOWN_HOSTS`、それも無ければ `./sftp_known_hosts` に TOFU で記録する(初回は記録して受け入れ、以後は一致しなければ拒否)。記録に失敗したときも、検証が働かないので接続を拒否する(以前は受け入れていた)。**既存の運用への影響**: 未設定で使っていた場合、次回の接続で初めて鍵が記録される。その後サーバーの鍵を変えたら、該当行を消してから再接続する。実測: 単体試験3件(初回の記録、同じ鍵は受け入れ、違う鍵は拒否、書けない場所では拒否)と SFTP 結合試験4件が成功。
**English**: Until now, leaving `known_hosts_path` unset meant the SFTP backup target's host key was never checked (everything was accepted). Now an unset path falls back to the `OPEN_RAID_Z_SFTP_KNOWN_HOSTS` environment variable, or `./sftp_known_hosts`, with TOFU (record and accept the first key, refuse any different key later). If the key cannot be recorded, the connection is refused, because checking would never work (it used to be accepted). **Effect on existing setups**: if you ran without the setting, the key is recorded on the next connection; after a legitimate server key change, delete that line and reconnect. Measured: 3 unit tests (first-use record, same key accepted, different key refused, unwritable path refused) and the 4 SFTP integration tests pass.

## 2026-12-11 試験の修正 / Test fix
**日本語**: rand を rstd-rand に置き換えた変更(2eb1105)のあと、SFTP 結合試験の偽サーバー(試験専用の russh)がホスト鍵を作れずコンパイルできなくなっていた(rstd-rand は rand_core の `CryptoRng` を実装しない)。鍵は rstd-ssh で作って OpenSSH 形式で読み込むように直した。rstd-ssh は b19cbce 以降(ハッシュ化 known_hosts・3DES/AES-192/scrypt の鍵)を使う(Cargo.lock は管理していないので、新しいビルドは自動で最新になる)。実測: `cargo test --features offsite_backup`(-j1)で全件成功。
**English**: After rand was swapped for rstd-rand (2eb1105), the SFTP integration test's fake server (test-only russh) could not create its host key and stopped compiling (rstd-rand does not implement rand_core's `CryptoRng`). The key is now made with rstd-ssh and loaded in OpenSSH format. rstd-ssh b19cbce or later is used (hashed known_hosts, 3DES/AES-192/scrypt keys; Cargo.lock is not tracked, so fresh builds pick up the latest). Measured: `cargo test --features offsite_backup` (-j1) passes everything.

## 2026-12-12 管理APIの版を削除 / Versionless admin API
**日本語**: `POST /open_raid_z.admin.v1.Admin/Status`・`/CreatePool` を `POST /open_raid_z.Admin/Status`・`/CreatePool` に統合し、`.v1` は猶予なしで削除(画面の呼び出しも同時に変更)。WSL で試験1件成功、実サーバーで新経路は到達(orzctl を偽の実行ファイルにして 502)、旧経路は 404 を実測。**未了**: 本番(VPS の open-raid-z は未コミット変更あり)への入れ替え。
**English**: `POST /open_raid_z.admin.v1.Admin/Status` and `/CreatePool` are now `POST /open_raid_z.Admin/Status` and `/CreatePool`; `.v1` is removed at once (the page's calls changed together). One WSL test passes; on a real server the new route is reached (502 with a fake orzctl) and the old one returns 404. **Open**: production swap (the VPS open-raid-z clone has uncommitted changes).

## 2026-12-12 open-raid-z 管理API: 本番入れ替え完了 / production swap done
**日本語**: `e39b53c` を WSL `Ubuntu-24.04`+`check-glibc.sh`(OK)でビルドし、VPS の `open-raid-z-web` をバックアップ(`web/target/release/open-raid-z-web.before-v1del-20261212`)付きで入れ替え。実測: 公開URL経由で新 `open_raid_z.Admin/Status` 200・旧 `.admin.v1.` 404・画面 200・エラーログ0。注意: 確認中に systemd の設定表示で管理トークンが画面に出たため、所有者はトークンの再発行を推奨。
**English**: Built `e39b53c` in WSL `Ubuntu-24.04` with `check-glibc.sh` (OK) and swapped `open-raid-z-web` on the VPS with a backup (`web/target/release/open-raid-z-web.before-v1del-20261212`). Measured through the public URL: new `open_raid_z.Admin/Status` 200, old `.admin.v1.` 404, page 200, no error logs. Note: the admin token was shown on screen while printing the systemd unit; the owner should rotate it.

## VersionLessAPI migration / 移行手順

### 日本語
1. 変更対象と現行利用者を調査し、追加項目の互換性を検査します。
2. 任意フィールド・別名・新しい操作を先に追加し、既存の呼び出しを保ちます。
3. テストとスキーマ互換性検査を実施し、非推奨項目の利用状況を計測します。
4. 利用ゼロと移行手順を確認した後に限り、削除を別変更として提案します。

### English
1. Identify affected contracts and consumers, then check compatibility for proposed additions.
2. Add optional fields, aliases or operations first while preserving existing callers.
3. Run tests and schema compatibility checks, and measure use of deprecated contracts.
4. Propose removal separately, only after confirming zero usage and a documented migration path.

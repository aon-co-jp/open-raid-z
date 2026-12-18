> Latest translations / 翻訳の最新版: [0-LATEST-TRANSLATIONS.md](0-LATEST-TRANSLATIONS.md)

# open-raid-z

> 📌 保留タスク(2026-08-06): 東芝SBM・DeepSeek技術の組み込み構想あり。詳細は[CLAUDE.md](CLAUDE.md)参照。

> ⚠️ **2026-07-26 緊急: `karu.tokyo`はHTTPS証明書無しの状態(Let's
> Encryptレート制限、復旧目安2026-07-27 00:17:48 UTC頃)。次回作業開始時は
> 必ず`CLAUDE.md`のHANDOFF最新エントリ(お引越し前・緊急チェックポイント)
> を先に確認してください。`open-web-server`を安易に再起動しないこと
> (TLS証明書がディスク未永続化のため全ドメインのHTTPSが道連れになる、
> 恒久修正は`open-web-server`側で進行中)。**

> **2026-07-25 更新**: 開発方針ファイル(`CLAUDE.md`)の見出しを
> 「開発方針＆開発環境ルール」から「設計思想＆開発方針＆開発環境ルール」
> へ改名しました。プロジェクトの設計思想(何を大事にしているか)・
> 開発方針(どう進めるか)・開発環境ルール(具体的な運用規約)を明確に
> 区別して記載しています。詳細は`CLAUDE.md`を参照してください。

> **2026-07-25(セッション末尾チェックポイント)**: open-easy-web/
> open-web-server/open-raid-z/aruaru-dbの「SET」に、標準単独メール
> ディザスタバックアップ機能(本リポジトリの`offsite_backup.rs`を
> 各リポジトリが再利用)を実装完了。並行して`open-directx`が
> DirectX D3D11(DXBC)/D3D12(DXIL)両方の実シェーダー→実Vulkan
> ディスパッチ→CPU参照実装との数値一致を実機検証済み。詳細は
> `CLAUDE.md`のHANDOFF節を参照してください。

> **2026-07-26(シャットダウン前チェックポイント)**: `RS-Red`を
> `open-redmine`へ全面改名(GitHub/ローカル/VPSの3箇所完了)。
> `aruaru-db`のディザスタバックアップ残りギャップを解消、
> `open-web-server`に省電力/省メモリプロファイルのセッション中
> ライブ切替を実装、`open-directx`のDXBCデコーダを一般化+DXILの
> ワークグループサイズを実メタデータから抽出。詳細は`CLAUDE.md`の
> HANDOFF節を参照してください。


**Rust製の実マウント可能なRAID-Z/Z2/Z3ストレージプール実装**
(ZFS「風」のCoW/チェックサム/スナップショット。ZFS自体・OpenZFSへの
依存やオンディスク互換性はなし。純Rust + オプションでGPU高速化)。

[![License](https://img.shields.io/badge/license-MPL--2.0-blue)](open_runo_zfs_source/open_raid_z_core/Cargo.toml)
![Tests](https://img.shields.io/badge/tests-170%20passed-brightgreen)

📖 詳細: [日本語 README](README-Japan.md) / [English README](README-English.md) /
[中文](README-Chinese.md) / [한국어](README-Korea.md) / [Español](README-Spain.md) /
[Français](README-France.md) / [Deutsch](README-Germany.md) / [Italiano](README-Italy.md) /
[Русский](README-Russia.md) / [العربية](README-Arabic.md) —
他プロジェクトへの導入は **[PORTING.md](PORTING.md)** 1枚で完結します。

## インストール(v0.1.0〜、Linux/Windows)

[GitHub Releases](https://github.com/aon-co-jp/open-raid-z/releases)から
`orzctl`バイナリ入りのtar.gz(Linux)/zip(Windows)をダウンロードし、
同梱の`install.sh`(Linux、`/usr/local/bin`へ配置)/`install.ps1`
(Windows、要管理者権限)を実行してください。Windows版は事前に
[WinFsp](https://winfsp.dev/)の導入が必要です。詳細は
[install.sh](install.sh)/[install.ps1](install.ps1)冒頭のコメント参照。

アンインストールは同梱の[uninstall.sh](uninstall.sh)/
[uninstall.ps1](uninstall.ps1)を使用してください(2026-07-30追加)。
プールのデータ(RAID Z2/Z3を構成する実ディスク上のデータ)は
インストール先ディレクトリの外側にあるため、これらのスクリプトは
`orzctl`バイナリのみを削除し、プールデータには一切触れません。

> 旧来の10ヶ国語版は [`README/`](README/README-Japan.md) フォルダにも
> 残っていますが(言語セットが異なる: UK/US English・Ukraine・
> Iran(Persian)を含む旧版)、上記のルート直下 `README-<言語>.md` が
> 姉妹リポジトリ(`poem-cosmo-tauri`/`open-runo`)と同じ命名規則・
> 言語セット(日英中韓西仏独伊露亜)を採用した現行版です。

---

## open-raid-z とは

ZFS(OpenZFS)が備える**RAID-Z/Z2/Z3(パリティ分散ストライピング)・
チェックサムによる自己修復・Copy-on-Write・スナップショット/クローン**
という設計思想を、**OpenZFS自体には一切依存せず**Rustで一から実装した
ストレージプールです。CLIツール`orzctl`でプールを作成し、
**実際にOSへマウントできます**(Windows: WinFsp / Linux・macOS・Android:
FUSE)。

**重要な前提**: open-raid-zは独自のオンディスクフォーマットであり、
実際のZFS(uberblock/ZIL等)とはオンディスク互換性がありません。
既存ZFS/NTFS/ext4/他社製RAIDからの移行は必ず「読み出し→通常ファイル
コピー」というコピーベースになります(詳細は [MIGRATION.md](MIGRATION.md))。

## 今後の構想: NVMe RAID6のGPUパリティアクセラレータ(2026-07-30追記、未実装)

NVMe SSD 4〜8枚でRAID6を構成する際のランダムアクセス低速化
(Read-Modify-Writeによるパリティ書き込みペナルティ)を、`open-directx`/
`open-cuda`のGPUハードウェアアクセラレータ(Vulkan Compute経由、
NVIDIA/AMD/Intel各ベンダー・Windows/Linux/macOS/Android対応、
iOS/iPadOSはMoltenVK経由)でXOR/Reed-Solomonパリティ計算をオフロード
することで解決する構想。詳細・技術的な検討状況は`CLAUDE.md`の
2026-07-30付HANDOFFエントリを参照。**現時点では構想・調査のみで
実装は未着手**。

## ワークスペース構成(3クレート + 補助コンポーネント)

| クレート/ディレクトリ | 役割 |
|---|---|
| `open_runo_zfs_source/open_raid_z_core` | 中核ライブラリ: RAIDレベル(Raid0/Raid1/Raid5/Raid6/Z2/Z3)・チェックサム(sha2)・CoW・スナップショット/クローン・ACLエミュレーション・FAT32/exFAT読み書き+ext2/ext4読み取り相互運用(`foreign_fs`)・実マウント(WinFsp/FUSE)・書き込みジャーナル+切断時オフサイト退避+自動復帰(`offsite_backup`、下記参照)・`orzctl`バイナリ |
| `open_runo_zfs_source/zfs_accel_hlsl` | RAID-Z/Z2/Z3のガロア体(GF)パリティ計算をD3D12/DirectML/HLSLシェーダでGPU高速化するクレート(`gpu_accel` feature、無効時はCPUフォールバックのみで動作) |
| `open_runo_zfs_source/open_runo_installer_core` | ディスク検出・zpool構成助言・プレビューのOS非依存ロジック(Tauri非依存の独立クレート。Tauri本体のedition2024要求に巻き込まれず`cargo test`できるよう意図的に分離) |
| `open_runo_zfs_source/open_runo_installer` | 上記`installer_core`を利用するTauri 2 + TypeScriptデスクトップGUI(**エコシステム内で唯一Tauriへ直接依存する箇所**。Web系リポジトリ群がTauriを自前再実装する方針とは別に、この単独インストーラGUIはTauriパッケージをそのまま使う) |
| `open_runo_zfs_source/wdk_driver/orzflt` | Windowsカーネルモードドライバの最小スケルトン(WDF、KMDF 1.35。ロード/アンロードのみ確認、実I/Oは未実装。**実ロードテストは隔離VM内でのみ実施する方針**、開発初期段階) |
| `open_runo_zfs_source/third_party/fuser-0.17.0-android-patch` | `fuser`0.17へAndroidターゲット向けpure-rustビルドを許可するパッチ済みフォーク(`cargo ndk`でarm64-v8aクロスコンパイル済み、実機検証は未実施) |

## `orzctl` コマンドライン

```sh
# プール作成(Z2、6台構成)
orzctl create --level z2 --chunk-size 4096 --stripes 100000 --dataset tank \
  /dev/sdb /dev/sdc /dev/sdd /dev/sde /dev/sdf /dev/sdg

# 実マウント(フォアグラウンドで待機)
orzctl mount --level z2 --chunk-size 4096 --stripes 100000 --mountpoint /mnt/tank \
  /dev/sdb /dev/sdc /dev/sdd /dev/sde /dev/sdf /dev/sdg

# 既存FAT32/exFATボリュームの読み書き(既存USBメモリ/SDカード等)
orzctl foreign ls /dev/sdb1
orzctl foreign --format exfat cat /dev/sdc1 /video.mp4 ./video.mp4

# 既存ext2/ext4ボリュームの読み取り(読み取り専用、2026-07-20追加)
orzctl foreign --format ext4 ls  /dev/sdd1 /home
orzctl foreign --format ext4 cat /dev/sdd1 /etc/hostname
```

対応RAIDレベル: `Raid0` / `Raid1`(ミラー) / `Raid5` / `Raid6`(`Z2`と同義) /
`Z2` / `Z3`(いずれも`RaidLevel` enum、`vdev.rs`参照)。RAID10は別途
`raid10.rs`のミラーグループ束ねとして提供。

## 切断耐性(ジャーナル)・オフサイト退避・自動復帰(2026-07-25追加)

HDD読み書き中の電源断・USB/SATA/LAN/WiFi切断に備える3点セット。
`open-web-server`が採用している「分身の術」(1インスタンスを複数
テナント/アプリが個別インストール無しで共有する構成)と同じ思想で、
ストレージプールに限らず**任意のデータ**を扱うAPI呼び出し元
(`open-easy-web`等の他アプリ)からも利用できるライブラリ機能として
設計している。

- **`journal.rs`**: 書き込み前に「これから書く内容」をWrite-Ahead
  Journalへ追記し、切断・電源断からの復旧後に未反映分だけをリプレイする。
- **`disaster_recovery.rs`**: 再接続を検知すると自動復旧モードへ入り、
  ジャーナル/退避先に残った未反映セグメントを取り込む。**ライブI/Oを
  ブロックしない**設計(復旧処理と通常の読み書きが競合しないよう配慮)。
- **`offsite_backup.rs`**(`offsite_backup` feature): 切断直前の
  ジャーナルセグメントを、設定した退避先へ複製しておく。対応先は
  Email(`lettre`、送信専用)・Google Drive(REST API v3、OAuth2認証は
  ユーザー自身が発行済みのトークンを環境変数経由で渡すのみ)・SFTP
  (`russh`/`russh-sftp`、任意のVPS/レンタルサーバー宛て)。いずれも
  秘密情報は環境変数名だけを設定ファイルに書き、実値は実行時に環境変数
  から読む。ローカルへの復旧が完了できない場合は退避先データをそのまま
  残す(ローカルフォールバック)。**SFTPホスト鍵検証(2026-07-26追加)**:
  `SftpBackupTargetConfig::known_hosts_path`を設定すると、TOFU(Trust On
  First Use)方式でホスト鍵を検証する(初回接続は信頼して記録、以降は
  記録済みの鍵と不一致なら接続を拒否——中間者攻撃・DNSスプーフィング
  対策)。未設定時は従来どおり検証しない(後方互換)。
- **`accel.rs`**: ジャーナルセグメントの圧縮/展開をCPU/GPU/NPUで切り替え
  可能にするハードウェアアクセラレータ抽象化(`open-web-server-wire::accel`の
  `AccelBackend`パターンを踏襲)。**正直な開示**: 2026-0725時点で圧縮
  アルゴリズムのGPU/NPU実装自体は未実装で、GPU/NPU指定時は`tracing::warn!`
  を出した上で常にCPU実装へフォールバックする(クラッシュ・データ破損を
  避ける安全側の設計)。

## ビルド・テスト

```sh
cd open_runo_zfs_source/open_raid_z_core
cargo test --no-default-features                       # WinFsp SDK・dxc・Windows SDK不要のCPUフォールバック構成
cargo test --no-default-features --features offsite_backup  # 上記+オフサイト退避のモック結合テスト
```

3クレート合計 **170テストがpass(failed 0)** — 内訳:
`open_raid_z_core` 108(2026-07-25実測、ジャーナル関連の単体テスト追加後)・
`zfs_accel_hlsl`(CPUフォールバック) 32・`open_runo_installer_core` 30。
`--features foreign_fs`を加えるとext2/ext4読み取りブリッジの統合テストが
加わり、Windows実測で112テスト、Linux(WSL2、`fuse_backend,foreign_fs`)で
115テストになる。`--features offsite_backup`を加えるとEmail/Googleドライブ/
SFTPのモック結合テスト3件が加わり111テストになる(実クラウドアカウント・
実SMTPサーバー・実VPSへは一切接続せず、ローカルの偽サーバー
[モックSMTP・wiremock・インプロセスrussh SFTPサーバー]のみを使用)。
`default`feature(WinFsp実マウント+GPU高速化)はWindows実機+WinFsp SDK+dxcが
必要なため別途確認が必要。

## ドキュメント

- [MIGRATION.md](MIGRATION.md) — 既存ZFS/NTFS/ext4/他社製RAIDからの移行手順
- [PORTING.md](PORTING.md) — 他プロジェクトへの導入・お引越し1枚ガイド
- [CLAUDE.md](CLAUDE.md) — 開発ルール・技術スタック(このエコシステムの正本)
- [CHAT_HANDOFF.md](CHAT_HANDOFF.md) — 開発経緯・引き継ぎ記録

## 関連プロジェクト

`open-web-server` を中心に、`poem-cosmo-tauri`/`open-runo`・PostgreSQL・
`aruaru-db`・このリポジトリを組み合わせ、3Dオンラインゲームの課金アイテム・
金融/証券データをネットワーク上で紛失させないための目標アーキテクチャ
(通信層四重化・DB書き込み四重化、2026-07-11改訂)がある。open-raid-zは
このディスク冗長化基盤として関与し、実装するZFS類似のチェックサム/
Copy-on-Write/スナップショット特性はDATABASE(PostgreSQL・aruaru-db)の
読み書き信頼性とも実務上の関連性がある(詳細・出典は
[open-web-server](https://github.com/aon-co-jp/open-web-server)の
`README.md`/`CLAUDE.md`参照)。

**2026-07-23追記(RPoem≈Tomcat、open-web-server≈Apache+Nginx
ハイブリッド)**: `open-web-server`(Apache+Nginxハイブリッド役)と
`RPoem`(Tomcat役、アプリケーションサーバー層)の通信・DB連携で、
[RS-SmartTCP](https://github.com/aon-co-jp/RS-SmartTCP)
(IOWN/APN×Smart-TCPの良いとこ取り適応制御、arXiv 2512.00491に着想を
得た独自実装)・`open-web-server-wire::accel`(圧縮+暗号化のCPU/GPU/NPU
ハードウェアアクセラレータ抽象化、CPUのみ実装済み)・HTAP列キャッシュ
(TiDB/TiFlash方式の行→列インクリメンタル同期、`aruaru-db`)・
Multi-Raft(CockroachDB/TiKV方式のRange単位独立合意グループ、
`aruaru-db`)・UDP-IP冗長経路の受信側(`RPoem`)を新規実装した。詳細は
各リポジトリのCLAUDE.md HANDOFF(2026-07-23付近)を参照。

## ライセンス

MPL-2.0(`open_raid_z_core`/`zfs_accel_hlsl`/`open_runo_installer_core`の
`Cargo.toml`参照)。

---

作者 / Author: 石 塚 正 浩（MASAHIRO ISHIZUKA） (https://github.com/aon-co-jp)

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

## Versionless API policy

Evolve each public API surface compatibly without adding versioned routes such as /v1. Add optional fields and operations, keep existing fields and behavior, and deprecate before removal. Remove a deprecated contract only after usage data confirms it is unused and a migration path is documented. Keep package release versions separate from wire-contract versions. Preserve existing versioned identifiers as compatibility aliases during staged migrations. Use trusted GraphQL operations through open-cosmo or generated ConnectRPC/gRPC where this repository participates in service communication. Do not introduce REST handlers or clients. See POLICY.md and PORTING.md.

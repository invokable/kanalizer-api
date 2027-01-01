# Kanalizer API

英単語をカタカナの読みに変換するWebアプリとAPIです。変換には[VOICEVOXのkanalizer](https://github.com/VOICEVOX/kanalizer)（Rust版）を使い、[Laravel for Rust](https://laravel.com/rust)で作っています。

公開先：https://kanalizer.laravel.cloud/

## 使い方（Web）

トップページで英単語や英文を入力すると、カタカナの読みに変換します。

- 英文をそのまま貼っても、単語ごとに変換してスペースや句読点、改行はそのまま残します（500文字まで）
- 大文字は小文字として扱い、数字や日本語はそのまま残ります
- 変換履歴は最大10件まで、このブラウザのcookieに保存されます（サーバーには残りません）

## 使い方（API）

```http
POST /api/kanalizer
Content-Type: application/json

{"text": "Kanalizer, KANALIZER!"}
```

```json
{"text": "カナライザー, カナライザー!"}
```

- 英文をそのまま送れます（1000文字まで）。単語ごとに変換し、スペースや句読点、改行、日本語や数字はそのまま残します
- 環境変数 `KANALIZER_TOKEN` を設定すると、`Authorization: Bearer <トークン>` が必須になります（不一致は401）。未設定（空）の場合は誰でも使えます
- 英字が1つも含まれていない場合は、元の文章をそのまま返します。入力が空・1000文字超えなどのバリデーションエラーは422です
- PHPからのサーバー間呼び出しを想定しているため、CORSは有効にしていません（ブラウザのJavaScriptからは呼べません）

## 自分で動かす

必要なもの：Rust、Node.js 24

```shell
git clone https://github.com/invokable/kanalizer-api.git
cd kanalizer-api
npm ci
cargo run -- key:generate   # .envの作成とAPP_KEYの生成
cargo run -- migrate        # SQLiteデータベースの作成
npm run dev                 # 開発サーバー（アプリ＋キュー＋Vite）
```

本番相当で動かす場合は、フロントエンドをビルドしてreleaseで実行します。

```shell
npm run build
cargo run --release
```

### 環境変数

`.env.example` を参照してください。このアプリ固有のものは次のとおりです。

| 変数 | 説明 |
| --- | --- |
| `KANALIZER_TOKEN` | APIのBearerトークン。未設定（空）ならAPIは誰でも使えます |
| `SESSION_DRIVER` | セッションの保存先。既定は `cookie`（履歴はcookieに保存） |

### 注意点

- kanalizerはcrates.ioに未公開のため、git依存で取り込んでいます（[公開要望issue](https://github.com/VOICEVOX/kanalizer/issues/45)）。バージョンは `Cargo.lock` で固定されます
- kanalizerのビルド時に、モデルをHugging Faceからダウンロードします。ビルド環境がインターネットに届かないとビルドできません
- 公開先はLaravel Cloudです。デプロイ時は `APP_ENV=production`、`APP_DEBUG=false` と、上記の環境変数を設定してください

## テスト

```shell
cargo test
npm run types:check
npm run check
```

## ライセンス

[MIT](LICENSE.md)

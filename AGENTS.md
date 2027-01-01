# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## このアプリについて（kanalizer-api）

英単語をカタカナの読みに変換するWebページ（トップ、誰でも利用可）とAPI（`POST /api/kanalizer`）です。変換は[VOICEVOXのkanalizer](https://github.com/VOICEVOX/kanalizer)（Rust版、crates.io未公開のためgit依存）。公開先は https://kanalizer.laravel.cloud/ （Laravel Cloud、本番は `KANALIZER_TOKEN` 設定済み）。説明文・UI・バリデーションメッセージ・コミットメッセージは日本語で書きます。

守るべき制約：

- kanalizerが受け付けるのは小文字a-zのみ。WebフォームもAPIも、前処理で文章を英字の連続と区切りに分け、単語ごとに小文字化して変換し、区切りを保って組み立て直す（`convert_sentence`）。無効文字を無視するオプション（`error_on_invalid_input: false`）は区切りが消えるので使わない。入力上限はWebが500文字、APIが1000文字
- 変換は必ず `kanalizer::convert(&text).perform()` を使う。`Kanalizer::new()` はモデルの重みを毎回作り直すので、リクエストごとに生成しない
- ハンドラーのモジュール名 `handlers::kanalizer` はクレート名 `kanalizer` と衝突する。ハンドラーファイル内で `use crate::http::handlers::kanalizer;` と書くとクレート側が隠れて壊れる（リダイレクトは `redirect!(super::kanalizer::index)`）
- APIは `KANALIZER_TOKEN` 設定時のみBearer必須（不一致は401、定数時間比較）。未設定・空文字は誰でも使える（フレームワークが空を未設定として扱う）。空白のみの値は設定ミスとして全拒否。トップページのAPI案内はトークン未設定時だけ表示する（`apiOpen` props）
- 変換履歴はセッション（`SESSION_DRIVER=cookie`）に最大10件。cookieの4KB制限があるので、履歴が膨らんだ場合は古いものから落とす（最新の1件は必ず残す）。同じ入力の再変換は重複させず先頭へ移動する
- Webの変換フォームには60回/分のレート制限（`Throttle`）が付いている。APIには付けていない
- APIはPHPからのサーバー間呼び出しだけを想定し、CORSは有効にしない（`src/config/cors.rs` の `paths` は空。設定ファイルごと消すとフレームワーク既定で `api/*` が全オリジン許可に戻るので消さない）
- kanalizerのビルド時にモデルをHugging Faceからダウンロードする。オフライン環境ではビルドできない
- テストは `tests/kanalizer.rs`。トークンの有無は `app_with_token` / `app_without_token` のfactoryで切り替える

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

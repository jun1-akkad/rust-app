# rust-app

- Laravel Rust を使ってみる
[Laravel](https://laravel.com/rust/docs)

### 参考サイト
- [Rust 製 Web フレームワーク Laravel Rust を試してみた](https://azukiazusa.dev/blog/try-laravel-rust)
- [Inertia and Vue in Laravel Rust, for Laravel developers](https://rustlaravel.com/posts/inertia-and-vue-in-laravel-rust/)


## laravel コマンドの準備
~/.zshrc の末尾に以下の行を追加する
```
export PATH="$HOME/.laravel/bin:$PATH"
```

## 開発環境の構築

clone 後の初回起動前には、以下のコマンドで環境を整える必要がある。
```bash
laravel key:generate
npm install
```

PostgreSQL, Redis, MailPit はDocker で動かすこととした。  
そのため、開発環境で動作確認を行うには、以下のコマンドを実行する。

```bash
docker compose up -d
laravel dev
```

初回はDB のマイグレートが必要。
```bash
laravel migrate --seed
```

## フロントエンドをVue.js に差し替え

Laravel Rust のフロントエンドのデフォルトはReact。  
今回はRust とPHP の違いに注力したいため、余計な学習コストを避けるためにも、使い慣れたVue.js に差し替える。

プロジェクト作成時に、laravel コマンドに`--inertia-vue` オプションを指定することで、差し替える必要がなくなるっぽい。。。
```
laravel new <<project-name>> --inertia-vue
```

## 認証機能を試してみる
[Authentication](https://laravel.com/rust/docs/authentication)

### Inertia の履歴暗号化（ログアウト後の「戻る」対策）
ログアウト後にブラウザの戻るボタンで認証済み画面が表示されないよう、src/http/middleware/handle_inertia_requests.rs で、履歴暗号化を有効化する。

```rust
// src/http/middleware/handle_inertia_requests.rs

impl inertia::Middleware for HandleInertiaRequests {
    // ...
 
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
```

### ログイン用のページを作成する
- resources/js/pages/auth/Login.vue（ログインフォーム）
- src/http/handlers/auth.rs（認証関連のハンドラ）

#### ハンドラのカスタマイズ
```rust
// src/http/handlers/auth.rs
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)  // ログイン状態を保持する。有効期限はデフォルト400日間。src/app.rs でカスタマイズ可能
        .throttle(Limit::per_minute(3))  // 1分回に3回まで。以降は429 をレスポンスする 
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
```

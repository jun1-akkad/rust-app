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

PostgreSQL, Redis, MailPit はDocker で動かすこととした。  
そのため、開発環境で動作確認を行うには、以下のコマンドを実行する。

```
docker compose up -d
laravel dev
```

## フロントエンドをVue.js に差し替え

Laravel Rust のフロントエンドのデフォルトはReact。  
今回はRust とPHP の違いに注力したい。  
余計な学習コストを避けるためにも、使い慣れたVue.js に差し替える。

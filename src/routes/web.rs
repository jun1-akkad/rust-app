use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequirePassword};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::*;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    // 未ログイン時のルーティング
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.inertia("/signup", "Auth/SignUp");
        route.post("/signup", signup::sign_up);
    });

    // ログイン時のルーティング
    route.middleware(Authenticate).group(|route| {
        route.get("/member", member::show);

        route.get("/confirm-password", password::show);

        route
            .post("/confirm-password", password::confirm)
            .middleware(Throttle::per_minute(5));

        // パスワード変更
        route.get("/update-password", password::update_show);
        route.post("/update-password", password::update);
    });

    // アクセス前に、改めてパスワードの確認が必要
    route
        .get("/settings/security", dashboard::show)
        .middleware(RequirePassword::default());

    route.post("/logout", auth::logout);

    // ハンドラを使ったルーティング
    route.get("/welcome", welcome::show);

    // クロージャを使ったルーティング
    route.get("/greeting", async || "Hello World");

    // パラメータを取得したルーティング
    route.get("/param/{param?}", async |Params(param): Params<Option<String>>| {
        format!("parameter: {}!", param.unwrap_or_else(|| "default".to_string()))
    });

    // リダイレクトのルーティング
    route.redirect("/home", "/");

    // タスク管理のルーティング
    route.get("/tasks", tasks::index);
    route.post("/tasks", tasks::store);
    route.patch("/tasks/{task}", tasks::update);
    route.delete("/tasks/{task}", tasks::destroy);

    route.fallback(async || laravel::abort(404));
}

use laravel::prelude::*;

use crate::http::handlers::{tasks, welcome};

pub fn routes(route: &mut Router) {
    // ビューを指定したルーティング
    route.inertia("/", "Home");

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

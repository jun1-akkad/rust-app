use crate::models::User;
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> Page {
    // 保持しているログイン状態であるかどうか
    let via_remember = auth.via_remember().await.unwrap_or(false);

    inertia::render("Home", props! { via_remember => via_remember })
}

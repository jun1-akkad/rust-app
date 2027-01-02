use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::home;
use crate::models::User;

// パスワード確認画面
#[laravel::auth::page(confirm_password)]
pub async fn show() -> Page {
    inertia::render("Auth/ConfirmPassword", props! {})
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    password: Password,
}

// パスワード確認
pub async fn confirm(auth: Auth<User>, form: Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.confirm_password(&form.password).await?;

    Ok(Redirect::intended(home::show, ()))
}

// パスワード変更リクエスト
#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

// パスワード変更画面
pub async fn update_show() -> Page {
    inertia::render("Auth/UpdatePassword", props! {})
}

// パスワード変更
pub async fn update(
    auth: Auth<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Password updated successfully"))
}

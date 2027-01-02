use crate::models::User;
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

pub async fn show(user: Authenticated<User>) -> Page {
    // ログイン中のユーザー情報をフロントエンドに渡す
    let props = props! {
        user => &*user,  // ユーザー情報をそのままフロントに渡す
        name => &user.name,  // ユーザーの情報の一部をフロントに渡す
    };
    inertia::render("MemberPage", props)
}

use app::http::handlers::{auth, home};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) -> laravel::Result<()> {
    app.get(route!(auth::show_login)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post(route!(auth::login)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response
        .assert_redirect_to_route(home::show, ())
        .assert_authenticated_as(&user);

    app.get(route!(home::show)?)
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("auth.user.id", user.id)
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password");

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(auth::login)?)
        .from(&route!(auth::show_login)?)
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logging_in_requires_an_email_and_password(app: Application) -> laravel::Result<()> {
    app.post(route!(auth::login)?)
        .form([("email", ""), ("password", "")])
        .await
        .assert_invalid(&["email", "password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(auth::show_login)?)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(auth::logout)?)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ())
        .assert_guest();

    Ok(())
}

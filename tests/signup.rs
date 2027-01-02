use app::http::handlers::home;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_signup_page_renders(app: Application) {
    app.get("/signup")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/SignUp");
}

#[laravel::test]
async fn users_can_sign_up(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/signup")
        .form([
            ("name", "New User"),
            ("email", "new@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await;

    let user = User::query()
        .filter(User::email.eq("new@example.com"))
        .first_or_fail()
        .await?;

    response
        .assert_redirect_to_route(home::show, ())
        .assert_authenticated_as(&user);

    app.assert_database_has(
        "users",
        json!({
            "name": "New User",
            "email": "new@example.com",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn signing_up_requires_matching_passwords(app: Application) -> laravel::Result<()> {
    app.post("/signup")
        .from("/signup")
        .form([
            ("name", "New User"),
            ("email", "new@example.com"),
            ("password", "password"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();

    app.assert_database_missing(
        "users",
        json!({
            "email": "new@example.com",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn signing_up_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("taken@example.com".to_string()))
        .create()
        .await?;

    app.post("/signup")
        .from("/signup")
        .form([
            ("name", "New User"),
            ("email", "taken@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_away_from_the_signup_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/signup")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());

    Ok(())
}

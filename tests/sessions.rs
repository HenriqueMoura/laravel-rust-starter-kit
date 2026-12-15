use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn the_home_page_redirects_to_the_dashboard(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn emails_are_matched_regardless_of_case(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/login")
        .form([("email", "Taylor@Example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_sent_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_dashboard_shows_user_stats(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    User::factory().unverified().count(2).create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.users", 3)
        .equals("stats.new_this_week", 3)
        .equals("stats.verified", 1)
        .has_count("recentUsers", 3)
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password");

    Ok(())
}

use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_the_settings(app: Application) {
    app.get("/settings/profile").await.assert_redirect_to("/login");
    app.get("/settings/password").await.assert_redirect_to("/login");
    app.get("/settings/appearance").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_settings_pages_render(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (uri, component) in [
        ("/settings/profile", "settings/Profile"),
        ("/settings/password", "settings/Password"),
        ("/settings/appearance", "settings/Appearance"),
    ] {
        app.get(uri)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Taylor Otwell"), ("email", "Taylor@Laravel.com")])
        .await
        .assert_redirect_to("/settings/profile");

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Taylor Otwell");
    assert_eq!(user.email, "taylor@laravel.com");

    Ok(())
}

#[laravel::test]
async fn users_can_keep_their_own_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Taylor Otwell"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/settings/password");

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("brand-new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_correct(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/password")
        .form([
            ("current_password", "wrong-password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("password", &user.password).await);

    Ok(())
}

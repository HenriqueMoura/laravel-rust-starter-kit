use app::models::User;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/users").await.assert_redirect_to("/login");
    app.get("/users/create").await.assert_redirect_to("/login");
    app.get(format!("/users/{}/edit", user.id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/users/{}", user.id))
        .await
        .assert_redirect_to("/login");

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn users_are_listed_ten_per_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    User::factory().count(11).create().await?;

    app.get("/users")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 10)
        .equals("users.total", 12)
        .equals("users.last_page", 2);

    app.get("/users?page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("users.data", 2);

    Ok(())
}

#[laravel::test]
async fn users_can_be_searched_by_name_or_email(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Taylor Otwell", email: "taylor@example.com" }).await?;
    create!(User::factory() { name: "Abigail", email: "abigail@laravel.test" }).await?;
    create!(User::factory() { name: "Jess", email: "jess@example.org" }).await?;

    app.get("/users?search=otwell")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.name", "Taylor Otwell")
        .equals("filters.search", "otwell");

    app.get("/users?search=laravel.test")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.name", "Abigail");

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/users")
        .acting_as(&user)
        .form([
            ("name", "Abigail"),
            ("email", "Abigail@Laravel.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to("/users");

    let created = User::first_where(User::email.eq("abigail@laravel.com"))
        .await?
        .expect("the user should be stored with a lowercased email");

    assert_eq!(created.name, "Abigail");
    assert!(hash::check("secret-password", &created.password).await);

    Ok(())
}

#[laravel::test]
async fn creating_a_user_validates_the_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/users")
        .acting_as(&user)
        .from("/users/create")
        .form([
            ("name", ""),
            ("email", user.email.as_str()),
            ("password", "secret-password"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get(format!("/users/{}/edit", other.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Edit")
        .equals("user.email", other.email.as_str())
        .missing("user.password");

    app.put(format!("/users/{}", other.id))
        .acting_as(&user)
        .form([("name", "New Name"), ("email", other.email.as_str())])
        .await
        .assert_redirect_to("/users");

    let updated = User::find_or_fail(other.id).await?;

    assert_eq!(updated.name, "New Name");
    assert!(hash::check("password", &updated.password).await);

    Ok(())
}

#[laravel::test]
async fn updating_a_user_can_set_a_new_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put(format!("/users/{}", other.id))
        .acting_as(&user)
        .form([
            ("name", other.name.as_str()),
            ("email", other.email.as_str()),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/users");

    let updated = User::find_or_fail(other.id).await?;

    assert!(hash::check("brand-new-password", &updated.password).await);

    Ok(())
}

#[laravel::test]
async fn a_user_cannot_take_another_users_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put(format!("/users/{}", other.id))
        .acting_as(&user)
        .from(&format!("/users/{}/edit", other.id))
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.delete(format!("/users/{}", other.id))
        .acting_as(&user)
        .from("/users?page=2")
        .await
        .assert_redirect_back();

    app.assert_model_missing(&other).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_their_own_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete(format!("/users/{}", user.id))
        .acting_as(&user)
        .from("/users")
        .await
        .assert_redirect_back();

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn a_missing_user_is_a_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/users/999999/edit").acting_as(&user).await.assert_not_found();

    Ok(())
}

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::toast;
use crate::models::User;

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(password, confirmed)]
    password: Option<Password>,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Users"));

    let users = User::query()
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| User::name.contains(term) | User::email.contains(term)),
        )
        .order_by(User::name)
        .order_by(User::id)
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("users/Index", props! { users, filters }))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New user"));

    inertia::render("users/Create", ())
}

pub async fn store(Valid(form): Valid<StoreUser>) -> laravel::Result<Redirect> {
    create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    toast::success("User created.")?;

    Ok(redirect!(index))
}

pub async fn edit(user: User) -> Page {
    head::merge(Head::new().title("Edit user"));

    inertia::render("users/Edit", props! { user })
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(current): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: &form.name,
        email: &form.email,
    })
    .await?;

    if let Some(password) = &form.password {
        // Changing a password signs out every session that isn't refreshed, so keep your own alive...
        if current.id == user.id {
            auth.update_password(password).await?;
        } else {
            update!(user { password: password }).await?;
        }
    }

    toast::success("User updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(current): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if current.id == user.id {
        toast::error("You cannot delete your own account.")?;

        return Ok(Redirect::back());
    }

    user.delete().await?;

    toast::success("User deleted.")?;

    Ok(Redirect::back())
}

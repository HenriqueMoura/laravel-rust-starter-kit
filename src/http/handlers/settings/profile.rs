use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn edit() -> Page {
    head::merge(Head::new().title("Profile settings"));

    inertia::render("settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user { ..form }).await?;

    toast::success("Profile updated.")?;

    Ok(redirect!(edit))
}

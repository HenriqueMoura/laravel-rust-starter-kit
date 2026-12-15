use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
struct Stats {
    users: u64,
    new_this_week: u64,
    verified: u64,
}

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    let stats = Stats {
        users: User::query().count().await?,
        new_this_week: User::query()
            .filter(User::created_at.ge(laravel::now().minus(7.days())))
            .count()
            .await?,
        verified: User::query()
            .filter(User::email_verified_at.is_not_null())
            .count()
            .await?,
    };

    let recent_users = User::query()
        .latest(User::created_at)
        .order_by(User::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { stats, recentUsers => recent_users },
    ))
}

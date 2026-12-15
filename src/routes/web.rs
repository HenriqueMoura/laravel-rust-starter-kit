use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::settings::{appearance, password, profile};
use crate::http::handlers::{dashboard, sessions, users};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/dashboard", dashboard::show);

        resource!(users).except([Action::Show]);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.get("/settings/password", password::edit);
        route.put("/settings/password", password::update);
        route.get("/settings/appearance", appearance::edit);
    });

    route.fallback(async || laravel::abort(404));
}

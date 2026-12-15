use laravel::inertia;
use serde_json::json;

pub fn success(message: &str) -> laravel::Result<()> {
    flash("success", message)
}

pub fn error(message: &str) -> laravel::Result<()> {
    flash("error", message)
}

fn flash(kind: &str, message: &str) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "type": kind, "message": message }))
}

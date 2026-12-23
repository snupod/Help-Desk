use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{CannedResponse, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCannedResponse {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(required, max_length(5000))]
    pub body: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_staff(&user)?;

    let responses = CannedResponse::query().latest(CannedResponse::id).get().await?;

    Ok(inertia::render("CannedResponses/Index", props! { responses }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewCannedResponse>,
) -> laravel::Result<Redirect> {
    require_staff(&user)?;

    create!(CannedResponse {
        title: &input.title,
        body: &input.body,
        created_by: user.id,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    canned_response: CannedResponse,
) -> laravel::Result<Redirect> {
    require_staff(&user)?;

    canned_response.delete().await?;

    Ok(Redirect::back())
}

fn require_staff(user: &User) -> laravel::Result<()> {
    if user.is_staff() {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

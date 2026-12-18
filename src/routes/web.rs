use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    auth, chat_streams, conversation_claims, conversation_escalations, conversation_messages, conversations, dashboard,
    tickets, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", auth::logout);

        route.get("/tickets", tickets::index);
        route.get("/tickets/create", tickets::create);
        route.post("/tickets", tickets::store);
        route.get("/tickets/{ticket}", tickets::show);
        route.post("/tickets/{ticket}", tickets::update);

        route.get("/chat", conversations::index);
        route.post("/chat", conversations::store);
        route.get("/chat/{conversation}", conversations::show);
        route.post("/chat/{conversation}/messages", conversation_messages::store);
        route.post("/chat/{conversation}/escalate", conversation_escalations::store);
        route.post("/chat/{conversation}/claim", conversation_claims::store);
        route.get("/chat/{conversation}/stream", chat_streams::show);
    });

    route.fallback(async || laravel::abort(404));
}

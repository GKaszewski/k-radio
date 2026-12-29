use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::handlers;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "K-Radio API",
        description = "Radio stations from your own music library.\n\n\
            Sign in at `/api/v1/auth/login` and send the access token as \
            `Authorization: Bearer <token>`. When it expires, swap the refresh token for new ones \
            at `/api/v1/auth/refresh`. The listening links of a station need no token.\n\n\
            Errors look like `{\"error\": {\"code\": \"NOT_FOUND\", \"message\": \"…\"}}`. \
            Calling too fast gives status 429.",
        license(name = "MIT")
    ),
    paths(
        handlers::server::handle_info,
        handlers::auth::handle_login,
        handlers::auth::handle_refresh,
        handlers::auth::handle_logout,
        handlers::users::handle_register,
        handlers::users::handle_get_profile,
        handlers::users::handle_change_password,
        handlers::library::handle_get,
        handlers::library::handle_connect,
        handlers::library::handle_disconnect,
        handlers::library::handle_refresh,
        handlers::library::handle_settings,
        handlers::library::handle_options,
        handlers::library::handle_favourites,
        handlers::library::handle_add_favourite,
        handlers::library::handle_remove_favourite,
        handlers::stations::handle_list,
        handlers::stations::handle_create,
        handlers::stations::handle_preview,
        handlers::stations::handle_get,
        handlers::stations::handle_history,
        handlers::stations::handle_update,
        handlers::stations::handle_delete,
        handlers::stations::handle_replace_link,
        handlers::station_list::handle_get,
        handlers::station_list::handle_replace,
        crate::listening::handler::handle_listen,
        crate::listening::station_list::handle_station_list,
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let scheme = SecurityScheme::Http(
            HttpBuilder::new()
                .scheme(HttpAuthScheme::Bearer)
                .bearer_format("JWT")
                .build(),
        );
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme("bearer", scheme);
    }
}

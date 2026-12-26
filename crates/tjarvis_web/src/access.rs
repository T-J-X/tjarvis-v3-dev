//! Central authorization for the admin API. Guild IDs supplied by a client
//! may narrow a request, but cannot select a different signed-in guild.
use super::*;
use axum::{
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
    RequestExt,
};

// DELETE requests usually have no JSON body in which to carry the audit actor.
#[derive(Clone)]
pub(super) struct Actor(pub Option<String>);

fn error(status: StatusCode, message: &'static str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn unavailable(_: impl std::fmt::Display) -> Response {
    error(
        StatusCode::SERVICE_UNAVAILABLE,
        "Could not verify admin access",
    )
}

pub(super) async fn current_session(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Option<AdminSessionPayload>, Response> {
    let Some(mut session) = read_admin_session(state, headers) else {
        return Ok(None);
    };
    if session.user_id.starts_with("dev:") {
        // read_admin_session also checks that the override remains configured.
        return Ok(Some(session));
    }
    let policy = admin_rbac(&state.pool, &session.guild_id)
        .await
        .map_err(unavailable)?;
    session.is_owner = state.config.discord.owner_user_id.as_ref() == Some(&session.user_id);
    let allowed = (session.is_owner && policy.owner_bypass)
        || session
            .role_ids
            .iter()
            .any(|role| policy.role_ids.contains(role));
    Ok(allowed.then_some(session))
}

pub(super) async fn guard(
    State(state): State<AppState>,
    route: MatchedPath,
    mut request: Request,
    next: Next,
) -> Result<Response, Response> {
    let read = matches!(*request.method(), Method::GET | Method::HEAD);
    if !admin_rbac_mode_enabled(&state) {
        let denied = if read {
            authorize_admin_read(&state, request.headers())
        } else {
            authorize_write(&state, request.headers())
        };
        if let Some(response) = denied {
            return Err(response);
        }
        request.extensions_mut().insert(Actor(None));
        return Ok(next.run(request).await);
    }

    let Some(session) = current_session(&state, request.headers()).await? else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "Discord admin session required",
        ));
    };
    let route = route.as_str();
    if route.starts_with("/api/backups") && !session.is_owner {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Only the owner can manage instance backups",
        ));
    }
    if !read
        && request
            .headers()
            .get("sec-fetch-site")
            .is_some_and(|v| v == "cross-site")
    {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Cross-site admin writes are not allowed",
        ));
    }

    let guild = &session.guild_id;
    if route.contains("{guild_id}") || route.contains("{id}") {
        let Path(params) = request
            .extract_parts::<Path<HashMap<String, String>>>()
            .await
            .map_err(IntoResponse::into_response)?;
        if params.get("guild_id").is_some_and(|value| value != guild) {
            return Err(error(
                StatusCode::FORBIDDEN,
                "Guild does not match the admin session",
            ));
        }
        if let Some(id) = params.get("id") {
            if !owns_record(&state.pool, route, id, guild).await? {
                return Err(error(StatusCode::NOT_FOUND, "Record not found"));
            }
        }
    }

    // List handlers historically default to the configured development guild,
    // "system", or all rows. Always supply the session guild for those reads.
    let mut scoped = false;
    let query = request.uri().query().unwrap_or_default();
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        if key == "guild_id" {
            if value != *guild || scoped {
                return Err(error(
                    StatusCode::FORBIDDEN,
                    "Guild does not match the admin session",
                ));
            }
            scoped = true;
        }
    }
    if read && !scoped {
        let separator = if query.is_empty() { "" } else { "&" };
        let uri = format!(
            "{}?{query}{separator}guild_id={guild}",
            request.uri().path()
        );
        *request.uri_mut() = uri.parse().map_err(unavailable)?;
    }

    if !read {
        request
            .extensions_mut()
            .insert(Actor(Some(session.user_id.clone())));
        let (mut parts, body) = request.into_parts();
        let bytes = axum::body::to_bytes(body, 2 * 1024 * 1024)
            .await
            .map_err(|_| {
                error(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "Admin request body too large",
                )
            })?;
        if bytes.is_empty() {
            request = Request::from_parts(parts, Body::empty());
        } else {
            let mut object: serde_json::Map<String, serde_json::Value> =
                serde_json::from_slice(&bytes)
                    .map_err(|_| error(StatusCode::BAD_REQUEST, "Expected a JSON object"))?;
            if object
                .get("guild_id")
                .is_some_and(|id| id.as_str() != Some(guild))
            {
                return Err(error(
                    StatusCode::FORBIDDEN,
                    "Guild does not match the admin session",
                ));
            }
            // Audit identity comes from the signed session. Preserve subject
            // fields such as target_user_id and poll participant user_id.
            let actor_field = match route {
                "/api/moderation/cases" => "moderator_user_id",
                "/api/moderation/cases/{id}/notes" => "author_user_id",
                _ => "actor_user_id",
            };
            object.insert(actor_field.to_owned(), session.user_id.into());
            parts.headers.remove(header::CONTENT_LENGTH);
            request = Request::from_parts(
                parts,
                Body::from(serde_json::to_vec(&object).map_err(unavailable)?),
            );
        }
    }
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    Ok(response)
}

// Use the matched route template, never an identifier or table name from the
// request. New ID routes must be classified explicitly before they are usable.
async fn owns_record(pool: &PgPool, route: &str, id: &str, guild: &str) -> Result<bool, Response> {
    let Some((resource, _)) = route.split_once("/{id}") else {
        return Ok(false);
    };
    let invalid_id = || error(StatusCode::BAD_REQUEST, "Invalid record ID");
    if resource == "/api/moderation/cases" {
        let id = id.parse::<i64>().map_err(|_| invalid_id())?;
        return sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM moderation_cases WHERE id = $1 AND guild_id = $2)",
        )
        .bind(id)
        .bind(guild)
        .fetch_one(pool)
        .await
        .map_err(unavailable);
    }
    let id = Uuid::parse_str(id).map_err(|_| invalid_id())?;
    macro_rules! owned {
        ($table:literal) => {
            concat!(
                "SELECT EXISTS (SELECT 1 FROM ",
                $table,
                " WHERE id = $1 AND guild_id = $2)"
            )
        };
    }
    let sql = match resource {
        "/api/webhooks" => owned!("webhooks"),
        "/api/webhook-deliveries" => owned!("webhook_deliveries"),
        "/api/scheduled-announcements" => owned!("scheduled_announcements"),
        "/api/translation/routes" => owned!("translation_routes"),
        "/api/translation/groups" => owned!("translation_groups"),
        "/api/translation/deliveries" => owned!("translation_deliveries"),
        "/api/events" => owned!("events"),
        "/api/events/sources" => owned!("event_sources"),
        "/api/events/series" => owned!("event_series"),
        "/api/events/reminders" => {
            "SELECT EXISTS (SELECT 1 FROM event_reminders r
            JOIN event_instances i ON i.id = r.event_instance_id JOIN events e ON e.id = i.event_id
            WHERE r.id = $1 AND e.guild_id = $2)"
        }
        "/api/automod/rules" => owned!("automod_rules"),
        "/api/onboarding/welcome-rules" => owned!("welcome_rules"),
        "/api/onboarding/goodbye-rules" => owned!("goodbye_rules"),
        "/api/onboarding/autorole-rules" => owned!("autorole_rules"),
        "/api/roles/panels" => owned!("role_panels"),
        "/api/roles/reaction-roles" => owned!("reaction_roles"),
        "/api/commands/custom" => owned!("custom_commands"),
        "/api/commands/aliases" => owned!("aliases"),
        "/api/tickets" => owned!("tickets"),
        "/api/tickets/categories" => owned!("ticket_categories"),
        "/api/forms" => owned!("forms"),
        "/api/polls" => owned!("polls"),
        "/api/giveaways" => owned!("giveaways"),
        "/api/economy/shop" => owned!("economy_shop_items"),
        "/api/music/queues" => owned!("music_queues"),
        "/api/music/tracks" => {
            "SELECT EXISTS (SELECT 1 FROM music_tracks t
            JOIN music_queues q ON q.id = t.queue_id WHERE t.id = $1 AND q.guild_id = $2)"
        }
        _ => return Ok(false),
    };
    sqlx::query_scalar(sql)
        .bind(id)
        .bind(guild)
        .fetch_one(pool)
        .await
        .map_err(unavailable)
}

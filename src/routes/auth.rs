use anyhow::anyhow;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use mongodb::bson::doc;
use mongodb::bson::oid::ObjectId;
use chrono::{Duration, Utc};
use tower_cookies::{Cookie, Cookies};
use tower_cookies::cookie::{SameSite, time};
use validator::Validate;

use crate::common::UserCommon;
use crate::database::Collection;
use crate::state::ArcState;
use crate::utils::auth::{create_access_token, generate_refresh_token, hash_password};
use crate::utils::extractors::AuthenticatedUser;
use crate::models::{CreateUser, LoginCredentials, RefreshToken, User, UserResponse};
use crate::error::{AppError, Result};

pub fn auth_router() -> Router<ArcState> {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/signup", post(signup))
        .route("/me", get(me))
}

async fn signup(
    State(state): State<ArcState>,
    cookies: Cookies,
    Json(mut user): Json<CreateUser>,
) -> Result<impl IntoResponse> {
    let row = get_user_by_email(&state, &user.email)
        .await?;

    if row.is_some() {
        return Err(AppError::BadRequest(anyhow!("Email must be unique")));
    }

    user.validate()
        .map_err(AppError::from_validation_error)?;

    user.password = hash_password(user.password.as_bytes())?;

    let id = Collection::Users
        .get(state.database())
        .insert_one(user)
        .await?
        .inserted_id
        .as_object_id()
        .ok_or(anyhow!("Failed to users tierlist id"))?;

    provide_new_tokens(state, cookies, id)
        .await
}

async fn login(
    State(state): State<ArcState>,
    cookies: Cookies,
    Json(credentials): Json<LoginCredentials>,
) -> impl IntoResponse {
    let user = get_user_by_email(&state, &credentials.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized(anyhow!("Invalid credentials")))?;

    let password_hash = PasswordHash::new(&user.password_hash)
        .map_err(|e| anyhow::Error::msg(e.to_string()))?;

    if Argon2::default().verify_password(credentials.password.as_bytes(), &password_hash).is_err() {
        return Err(AppError::Unauthorized(anyhow!("Invalid credentials")));
    };

    provide_new_tokens(state, cookies, user.id)
        .await
}

async fn refresh(
    State(state): State<ArcState>,
    cookies: Cookies,
) -> impl IntoResponse {
    let refresh_cookie = cookies.get("refresh_token")
        .ok_or_else(|| AppError::Unauthorized(anyhow!("No refresh token")))?
        .value()
        .to_owned();

    let filter = doc! { "refresh": &refresh_cookie };

    let token: RefreshToken = Collection::RefreshTokens
        .get(state.database())
        .find_one(filter.clone())
        .await?
        .ok_or_else(|| AppError::Unauthorized(anyhow!("Invalid refresh token")))?;

    Collection::RefreshTokens
        .get::<RefreshToken>(state.database())
        .delete_one(filter)
        .await?;

    if token.expires_at < Utc::now().timestamp() {
        return Err(AppError::Unauthorized(anyhow!("Invalid refresh token")));
    }

    provide_new_tokens(state, cookies, token.user_id)
        .await
}

async fn logout(
    State(state): State<ArcState>,
    cookies: Cookies
) -> Result<impl IntoResponse> {
    cookies.remove(Cookie::from("access_token"));

    if let Some(refresh) = cookies.get("refresh_token") {
        Collection::RefreshTokens
            .get::<RefreshToken>(state.database())
            .delete_one(doc! { "refresh": refresh.value() })
            .await?;

        cookies.remove(Cookie::from("refresh_token"));
    }

    Ok(())
}

async fn me(
    State(state): State<ArcState>,
    AuthenticatedUser(id): AuthenticatedUser,
) -> Result<impl IntoResponse> {
    let user: UserResponse = state
        .database()
        .get_user_by_id(id)
        .await?
        .into();

    Ok(user)
}

async fn get_user_by_email(state: &ArcState, email: &str) -> Result<Option<User>> {
    let user: Option<User> = Collection::Users
        .get(&state.database())
        .find_one(doc! {
            "email": email
        })
        .await?;

    Ok(user)
}

async fn provide_new_tokens(
    state: ArcState,
    cookies: Cookies,
    user_id: ObjectId
) -> Result<impl IntoResponse> {
        const TOKEN_TIME_LIMIT: i64 = 15;
        let access = create_access_token(user_id, state.config().jwt_secret(), TOKEN_TIME_LIMIT)?;
        let refresh = generate_refresh_token();
        let expires_at = Utc::now() + Duration::days(*state.config().refresh_days_limit());

        let token = RefreshToken::new(refresh, user_id, expires_at.timestamp());

        Collection::RefreshTokens
            .get::<RefreshToken>(state.database())
            .insert_one(&token)
            .await?;

        let base = ("access_token", access);
        let max_age = time::Duration::minutes(TOKEN_TIME_LIMIT);
        let cookie = create_secure_cookie(base, max_age);
        cookies.add(cookie);

        let base = ("refresh_token", token.refresh);
        let max_age = time::Duration::minutes(*state.config().refresh_days_limit());
        let cookie = create_secure_cookie(base, max_age);
        cookies.add(cookie);

        Ok(())
}

fn create_secure_cookie<'a, C: Into<Cookie<'a>>>(
    base: C,
    max_age: time::Duration,
) -> Cookie<'a> {
    Cookie::build(base)
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Strict)
        .max_age(max_age)
        .build()
}


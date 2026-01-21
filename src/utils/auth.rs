use anyhow::anyhow;
use argon2::{Argon2, PasswordHasher, password_hash::{SaltString, rand_core::{OsRng, RngCore}}};
use axum::{RequestPartsExt, http::request::Parts};
use axum_extra::{TypedHeader, headers::{Authorization, authorization::Bearer}};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use chrono::{Duration, Utc};
use mongodb::bson::oid::ObjectId;
use jsonwebtoken::{DecodingKey, Validation, decode, encode, EncodingKey, Header};
use rand::{Rng, seq::IndexedRandom};


use crate::{error::{AppError, Result}, models::{Claims, User}};

pub async fn get_token_from_parts(parts: &mut Parts) -> Result<Authorization<Bearer>> {
    let TypedHeader(auth) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthorized(anyhow!("Missing auth header")))?;

    Ok(auth)
}

pub fn create_access_token(user_id: ObjectId, secret: &[u8]) -> Result<String> {
    let now = Utc::now();
    let exp = now + Duration::minutes(15);

    let claims = Claims::new(
        user_id.to_string(),
        exp.timestamp() as usize,
        now.timestamp() as usize,
    );

    Ok(encode(&Header::default(), &claims, &EncodingKey::from_secret(secret))?)
}

pub fn generate_refresh_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    BASE64_URL_SAFE_NO_PAD.encode(&bytes)
}

pub fn validate_access_token(
    auth: Authorization<Bearer>,
    jwt_secret: &[u8],
) -> Result<ObjectId> {
    let token_data = decode::<Claims>(
        auth.token(),
        &DecodingKey::from_secret(jwt_secret),
        &Validation::default()
    )
    .map_err(|e| AppError::Unauthorized(anyhow!(e)))?;

    let id: ObjectId = ObjectId::parse_str(token_data.claims.sub)?;
    Ok(id)
}

pub fn hash_password(password: &[u8]) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    
    Ok(Argon2::default()
        .hash_password(password, &salt)
        .map_err(|e| anyhow!(e.to_string()))?
        .to_string())
}

pub fn generate_random_user() -> User {
    let mut rng = rand::rng();
    let adjectives = [
        "Curious", "Bold", "Silent", "Witty", "Opinionated",
        "Clever", "Sneaky", "Quirky", "Chill", "Passionate",
        "Shy", "Honest", "Casual"
    ];

    let tier_nouns = [
        "Ranker", "Critic", "Judge", "Voter", "Tiermaker",
        "Sorter", "Rater", "Reviewer", "Champion",
        "Contender", "TierHero", "Debater", "TierFan"
    ];

    let adjective = adjectives.choose(&mut rng).unwrap();
    let noun = tier_nouns.choose(&mut rng).unwrap();
    let number = rng.random_range(10..100);

    User { 
        username: format!("{}{}{}", adjective, noun, number),
        ..Default::default()
    }
}
use sqlx::PgPool;
use crate::errors::{AppError, ApiResult};
use crate::models::AppUser;

pub struct ConsumedOAuthState {
    pub nonce: Option<String>,
}

pub struct UserRepo;

impl UserRepo {
    pub async fn init(pool: &PgPool) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id BIGSERIAL PRIMARY KEY,
                email TEXT,
                name TEXT,
                avatar_url TEXT,
                role TEXT NOT NULL DEFAULT 'user',
                provider TEXT NOT NULL,
                provider_subject TEXT NOT NULL,
                password_hash TEXT,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                UNIQUE(provider, provider_subject)
            )
            "#,
        )
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS oauth_states (
                state TEXT PRIMARY KEY,
                nonce TEXT,
                provider TEXT NOT NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn upsert_oauth_user(
        pool: &PgPool,
        provider: &str,
        subject: &str,
        email: Option<&str>,
        name: Option<&str>,
        avatar_url: Option<&str>,
    ) -> ApiResult<AppUser> {
        let user = sqlx::query_as::<_, AppUser>(
            r#"
            INSERT INTO users (email, name, avatar_url, role, provider, provider_subject)
            VALUES ($1, $2, $3, 'user', $4, $5)
            ON CONFLICT (provider, provider_subject)
            DO UPDATE SET email = COALESCE(EXCLUDED.email, users.email),
                          name = COALESCE(EXCLUDED.name, users.name),
                          avatar_url = COALESCE(EXCLUDED.avatar_url, users.avatar_url)
            RETURNING id, email, name, avatar_url, role, provider, provider_subject, created_at
            "#,
        )
        .bind(email)
        .bind(name)
        .bind(avatar_url)
        .bind(provider)
        .bind(subject)
        .fetch_one(pool)
        .await
        .map_err(AppError::from)?;
        Ok(user)
    }

    pub async fn create_local_user(
        pool: &PgPool,
        email: &str,
        password_hash: &str,
        name: Option<&str>,
    ) -> ApiResult<AppUser> {
        let user = sqlx::query_as::<_, AppUser>(
            r#"
            INSERT INTO users (email, name, role, provider, provider_subject, password_hash)
            VALUES ($1, $2, 'user', 'local', $1, $3)
            RETURNING id, email, name, avatar_url, role, provider, provider_subject, created_at
            "#,
        )
        .bind(email)
        .bind(name)
        .bind(password_hash)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(ref db) if db.constraint() == Some("users_provider_provider_subject_key") => {
                AppError::conflict("A user with this email already exists.")
            }
            other => AppError::from(other),
        })?;
        Ok(user)
    }

    pub async fn find_local_by_email(pool: &PgPool, email: &str) -> ApiResult<Option<(AppUser, String)>> {
        let row = sqlx::query_as::<_, (i64, Option<String>, Option<String>, Option<String>, String, String, String, chrono::DateTime<chrono::Utc>, Option<String>)>(
            r#"SELECT id, email, name, avatar_url, role, provider, provider_subject, created_at, password_hash
               FROM users WHERE provider='local' AND provider_subject=$1"#,
        )
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)?;
        Ok(row.map(|(id,email,name,avatar_url,role,provider,provider_subject,created_at,password_hash)| {
            (AppUser { id, email, name, avatar_url, role, provider, provider_subject, created_at }, password_hash.unwrap_or_default())
        }))
    }

    pub async fn find_by_id(pool: &PgPool, id: i64) -> ApiResult<Option<AppUser>> {
        let user = sqlx::query_as::<_, AppUser>(
            r#"SELECT id, email, name, avatar_url, role, provider, provider_subject, created_at FROM users WHERE id=$1"#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)?;
        Ok(user)
    }

    pub async fn save_oauth_state(pool: &PgPool, state: &str, nonce: Option<&str>, provider: &str) -> ApiResult<()> {
        sqlx::query("INSERT INTO oauth_states (state, nonce, provider) VALUES ($1,$2,$3)")
            .bind(state).bind(nonce).bind(provider)
            .execute(pool).await.map_err(AppError::from)?;
        Ok(())
    }

    pub async fn consume_oauth_state(pool: &PgPool, state: &str, provider: &str) -> ApiResult<Option<ConsumedOAuthState>> {
        let row = sqlx::query_scalar::<_, Option<String>>(
            "DELETE FROM oauth_states WHERE state=$1 AND provider=$2 AND created_at > NOW() - INTERVAL '10 minutes' RETURNING nonce",
        )
        .bind(state).bind(provider)
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)?;
        Ok(row.map(|nonce| ConsumedOAuthState { nonce }))
    }
}

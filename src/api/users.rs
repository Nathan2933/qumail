use actix_web::{web, HttpResponse, Responder};
use sqlx::{SqlitePool, Row};
use uuid::Uuid;
use chrono::Utc;

use crate::error::Result;
use crate::models::user::UserResponse;

async fn get_users(pool: web::Data<SqlitePool>) -> Result<impl Responder> {
    // Get all users from database
    let rows = sqlx::query("SELECT id, username, email, created_at FROM users ORDER BY username")
        .fetch_all(pool.get_ref())
        .await?;

    let mut users = Vec::new();
    for row in rows {
        let id_str: String = row.get(0);
        let user = UserResponse {
            id: Uuid::parse_str(&id_str).unwrap_or_default(),
            username: row.get(1),
            email: row.get(2),
            created_at: chrono::DateTime::parse_from_rfc3339(row.get::<String, _>(3).as_str())
                .unwrap_or_else(|_| Utc::now().into())
                .with_timezone(&Utc),
        };
        users.push(user);
    }

    Ok(HttpResponse::Ok().json(users))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .route("", web::get().to(get_users))
    );
}











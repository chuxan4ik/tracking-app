use rocket::serde::json::Json;
use rocket::State;
use rocket::response::status::Created;
use rocket::http::Status;
use crate::db::DbPool;
use crate::models::{Delivery, NewDelivery, StatusUpdate, StatusHistory};
use chrono::Utc;
use uuid::Uuid;

#[get("/api/deliveries")]
pub async fn list_deliveries(pool: &State<DbPool>) -> Result<Json<Vec<Delivery>>, Status> {
    let deliveries = sqlx::query_as!(
        Delivery,
        "SELECT id, tracking_number, description, sender, recipient, current_status, created_at, updated_at
         FROM deliveries ORDER BY created_at DESC"
    )
    .fetch_all(&**pool)
    .await
    .map_err(|_| Status::InternalServerError)?;
    Ok(Json(deliveries))
}

#[post("/api/deliveries", format = "json", data = "<new_delivery>")]
pub async fn create_delivery(pool: &State<DbPool>, new_delivery: Json<NewDelivery>) -> Result<Created<Json<Delivery>>, Status> {
    let tracking_number = if new_delivery.tracking_number.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        new_delivery.tracking_number.clone()
    };
    let now = Utc::now();
    let initial_status = "Создана".to_string();

    let mut tx = pool.begin().await.map_err(|_| Status::InternalServerError)?;

    let delivery = sqlx::query_as!(
        Delivery,
        "INSERT INTO deliveries (tracking_number, description, sender, recipient, current_status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         RETURNING id, tracking_number, description, sender, recipient, current_status, created_at, updated_at",
        tracking_number,
        new_delivery.description,
        new_delivery.sender,
        new_delivery.recipient,
        initial_status,
        now,
        now
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| Status::InternalServerError)?;

    sqlx::query!(
        "INSERT INTO status_history (delivery_id, status, changed_at) VALUES (?, ?, ?)",
        delivery.id,
        initial_status,
        now
    )
    .execute(&mut *tx)
    .await
    .map_err(|_| Status::InternalServerError)?;

    tx.commit().await.map_err(|_| Status::InternalServerError)?;

    Ok(Created::new(format!("/api/deliveries/{}", delivery.id)).body(Json(delivery)))
}

// Аналогично реализуйте остальные обработчики: get_delivery, update_status, delete_delivery, get_history
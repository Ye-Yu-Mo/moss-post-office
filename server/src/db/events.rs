use crate::{db::Db, error::ApiError};

pub struct NewEvent {
    pub name: String,
    pub payload: Option<String>,
    pub client_ts: i64,
}

impl Db {
    /// Inserts a batch and charges it to the viewer's daily telemetry quota.
    /// Returns false when the quota would be exceeded; nothing is written.
    pub async fn insert_events_with_quota(
        &self,
        user_id: String,
        events: Vec<NewEvent>,
        bytes: i64,
        daily_cap: i64,
        created_at: i64,
    ) -> Result<bool, ApiError> {
        let mut tx = self.pool().begin().await?;
        let day = created_at / 86_400;
        let charged = sqlx::query(
            "INSERT INTO event_usage (user_id, day, bytes)
             SELECT $1, $2, $3 WHERE $3 <= $4
             ON CONFLICT (user_id, day) DO UPDATE
             SET bytes = event_usage.bytes + EXCLUDED.bytes
             WHERE event_usage.bytes + EXCLUDED.bytes <= $4
             RETURNING bytes",
        )
        .bind(&user_id)
        .bind(day)
        .bind(bytes)
        .bind(daily_cap)
        .fetch_optional(&mut *tx)
        .await?;
        if charged.is_none() {
            tx.rollback().await?;
            return Ok(false);
        }
        for event in events {
            sqlx::query(
                "INSERT INTO events (user_id, name, payload, client_ts, created_at)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(&user_id)
            .bind(event.name)
            .bind(event.payload)
            .bind(event.client_ts)
            .bind(created_at)
            .execute(&mut *tx)
            .await?;
        }
        // Keep the table bounded: one sweep per hour, 30-day retention.
        if created_at % 3600 < 60 {
            sqlx::query("DELETE FROM events WHERE created_at < $1")
                .bind(created_at - 30 * 86_400)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(true)
    }
}

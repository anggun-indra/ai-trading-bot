//! Journal repository — persists journal entries to PostgreSQL.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use domain::enums::*;
use domain::types::*;

/// Journal repository — persists and queries journal entries.
pub struct JournalRepository {
    pool: PgPool,
}

impl JournalRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Record a journal entry.
    pub async fn record(
        &self,
        event_type: &str,
        pair: Option<&str>,
        signal_id: Option<Uuid>,
        order_id: Option<Uuid>,
        execution_mode: ExecutionMode,
        decision: &str,
        reason: &str,
        metadata: Option<serde_json::Value>,
    ) -> Result<JournalEntry, sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        let row = sqlx::query_as::<_, JournalRow>(
            r#"
            INSERT INTO journal_entries
              (id, event_type, pair, signal_id, order_id, execution_mode, decision, reason, metadata, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING id, event_type, pair, signal_id, order_id, execution_mode, decision, reason, metadata, created_at
            "#,
        )
        .bind(id)
        .bind(event_type)
        .bind(pair)
        .bind(signal_id)
        .bind(order_id)
        .bind(execution_mode.to_string())
        .bind(decision)
        .bind(reason)
        .bind(metadata)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    /// Record a signal event.
    pub async fn record_signal(
        &self,
        signal: &TradingSignal,
        decision: &str,
        reason: &str,
    ) -> Result<JournalEntry, sqlx::Error> {
        self.record(
            "signal",
            Some(&signal.pair),
            Some(signal.id),
            None,
            ExecutionMode::Paper,
            decision,
            reason,
            None,
        )
        .await
    }

    /// Record an order event.
    pub async fn record_order(
        &self,
        order: &Order,
        decision: &str,
        reason: &str,
    ) -> Result<JournalEntry, sqlx::Error> {
        self.record(
            "order",
            Some(&order.pair),
            order.signal_id,
            Some(order.id),
            order.execution_mode,
            decision,
            reason,
            None,
        )
        .await
    }

    /// Record a risk rejection.
    pub async fn record_rejection(
        &self,
        signal: &TradingSignal,
        violations: &[String],
    ) -> Result<JournalEntry, sqlx::Error> {
        let reason = violations.join("; ");
        self.record(
            "rejection",
            Some(&signal.pair),
            Some(signal.id),
            None,
            ExecutionMode::Paper,
            "REJECTED",
            &reason,
            Some(serde_json::json!({ "violations": violations })),
        )
        .await
    }

    /// Get recent journal entries.
    pub async fn get_recent(&self, limit: i32) -> Result<Vec<JournalEntry>, sqlx::Error> {
        let rows = sqlx::query_as::<_, JournalRow>(
            r#"SELECT id, event_type, pair, signal_id, order_id, execution_mode, decision, reason, metadata, created_at
               FROM journal_entries
               ORDER BY created_at DESC
               LIMIT $1"#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    /// Record a system event (e.g. emergency stop, resume).
    pub async fn record_system_event(
        &self,
        decision: &str,
        reason: &str,
    ) -> Result<JournalEntry, sqlx::Error> {
        self.record(
            "system",
            None,
            None,
            None,
            ExecutionMode::Paper,
            decision,
            reason,
            None,
        )
        .await
    }

    /// List journal entries (alias for get_recent, used by API handler).
    pub async fn list_entries(&self, limit: i32) -> Result<Vec<JournalEntry>, sqlx::Error> {
        self.get_recent(limit).await
    }

    /// Get filtered journal entries.
    pub async fn get_filtered(
        &self,
        event_type: Option<&str>,
        decision: Option<&str>,
        pair: Option<&str>,
        from: Option<chrono::DateTime<Utc>>,
        to: Option<chrono::DateTime<Utc>>,
        limit: i32,
    ) -> Result<Vec<JournalEntry>, sqlx::Error> {
        // Build SQL string first (no borrow held yet)
        let mut sql = String::from(
            "SELECT id, event_type, pair, signal_id, order_id, execution_mode, decision, reason, metadata, created_at FROM journal_entries WHERE 1=1",
        );

        let mut idx: i32 = 1;
        if event_type.is_some() {
            sql.push_str(&format!(" AND event_type = ${}", idx));
            idx += 1;
        }
        if decision.is_some() {
            sql.push_str(&format!(" AND decision = ${}", idx));
            idx += 1;
        }
        if pair.is_some() {
            sql.push_str(&format!(" AND pair = ${}", idx));
            idx += 1;
        }
        if from.is_some() {
            sql.push_str(&format!(" AND created_at >= ${}", idx));
            idx += 1;
        }
        if to.is_some() {
            sql.push_str(&format!(" AND created_at <= ${}", idx));
            idx += 1;
        }
        sql.push_str(&format!(" ORDER BY created_at DESC LIMIT ${}", idx));

        // Now build query (no aliasing issue since sql is fully built)
        let mut q = sqlx::query_as::<_, JournalRow>(&sql);
        idx = 1;
        if let Some(et) = event_type {
            q = q.bind(et);
            idx += 1;
        }
        if let Some(d) = decision {
            q = q.bind(d);
            idx += 1;
        }
        if let Some(p) = pair {
            q = q.bind(p);
            idx += 1;
        }
        if let Some(f) = from {
            q = q.bind(f);
            idx += 1;
        }
        if let Some(t) = to {
            q = q.bind(t);
            idx += 1;
        }
        q = q.bind(limit);

        let rows = q.fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    /// Get journal entries for a specific signal.
    pub async fn get_for_signal(&self, signal_id: Uuid) -> Result<Vec<JournalEntry>, sqlx::Error> {
        let rows = sqlx::query_as::<_, JournalRow>(
            r#"SELECT id, event_type, pair, signal_id, order_id, execution_mode, decision, reason, metadata, created_at
               FROM journal_entries
               WHERE signal_id = $1
               ORDER BY created_at DESC"#,
        )
        .bind(signal_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }
}

// Internal row type matching DB schema
#[derive(sqlx::FromRow)]
struct JournalRow {
    id: Uuid,
    event_type: String,
    pair: Option<String>,
    signal_id: Option<Uuid>,
    order_id: Option<Uuid>,
    execution_mode: String,
    decision: String,
    reason: String,
    metadata: Option<serde_json::Value>,
    created_at: DateTime<Utc>,
}

impl From<JournalRow> for JournalEntry {
    fn from(row: JournalRow) -> Self {
        Self {
            id: row.id,
            event_type: row.event_type,
            pair: row.pair,
            signal_id: row.signal_id,
            order_id: row.order_id,
            execution_mode: row.execution_mode.parse().unwrap_or(ExecutionMode::Paper),
            decision: row.decision,
            reason: row.reason,
            metadata: row.metadata,
            created_at: row.created_at,
        }
    }
}

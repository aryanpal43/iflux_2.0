use sqlx::PgPool;

pub async fn connect_db() -> Option<PgPool> {
    match PgPool::connect("postgres://yugabyte:iFluxAdmin2026!@127.0.0.1:54333/iflux_pbx").await {
        Ok(pool) => Some(pool),
        Err(e) => {
            eprintln!("Warning: Database connection failed: {}", e);
            None
        }
    }
}
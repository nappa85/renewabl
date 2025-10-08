use std::sync::Arc;

use deadpool_diesel::postgres::Pool;

#[derive(Clone)]
pub struct State {
    pub pool: Arc<Pool>,
}

impl State {
    pub fn new(pool: Pool) -> Self {
        Self {
            pool: Arc::new(pool),
        }
    }
}

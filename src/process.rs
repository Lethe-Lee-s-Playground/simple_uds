use axum::extract::{Extension, State};
use tokio::time::Instant;

#[derive(Debug, Clone)]
pub struct DeamonState {
    pub start_time: Instant,
}

impl Default for DeamonState {
    fn default() -> Self {
        Self {
            start_time: tokio::time::Instant::now(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RequestExtension {
    pub request_time: Instant,
}

pub async fn simple_handle(
    State(state): State<DeamonState>,
    Extension(time): Extension<RequestExtension>,
) -> String {
    format!(
        "Through Unix Socket. You called at {}ns since the server started.\n",
        time.request_time
            .duration_since(state.start_time)
            .as_nanos()
    )
}

use std::path::Path as StdPath;
use std::{error::Error, fs};

use axum::routing::IntoMakeService;
use tokio::net::UnixListener;

use axum::body::Body;
use axum::extract::Request;

use axum::{Router, routing::get};

use tokio::time::Instant;

mod process;

use process::{DeamonState, RequestExtension, simple_handle};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let path = StdPath::new("/tmp/hyperlocal.sock");

    if path.exists() {
        fs::remove_file(path)?;
    }

    let listener = UnixListener::bind(path)?;
    println!("Listening for connections at {}.", path.display());

    let time_layer = tower::ServiceBuilder::new().layer(axum::middleware::from_fn(
        |mut req: Request<Body>, next: axum::middleware::Next| async {
            req.extensions_mut().insert(RequestExtension {
                request_time: Instant::now(),
            });
            next.run(req).await
        },
    ));

    let app: Router<()> = Router::new()
        .route("/", get(simple_handle))
        .with_state(DeamonState::default())
        .layer(time_layer);

    let app: IntoMakeService<Router<_>> = app.into_make_service();

    axum::serve(listener, app).await.unwrap();

    Ok(())
}

use anyhow::Context;
use axum::{Router, response::Html, routing::get};
use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    view! { <h1>"Hello from microdocodon"</h1> }
}

async fn index() -> Html<String> {
    Html(view! { <App/> }.to_html())
}

/// Installs the shutdown signal handlers and returns a future that completes
/// when the process is asked to stop.
///
/// Handling SIGTERM matters in a container: the kernel ignores unhandled
/// signals sent to PID 1, so without it `docker stop` waits for its timeout
/// and then sends SIGKILL.
#[cfg(unix)]
fn shutdown_signal() -> anyhow::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt =
        signal(SignalKind::interrupt()).context("failed to install SIGINT handler")?;
    let mut terminate =
        signal(SignalKind::terminate()).context("failed to install SIGTERM handler")?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
    })
}

/// Installs the Ctrl-C handler and returns a future that completes when the
/// process is asked to stop.
#[cfg(windows)]
fn shutdown_signal() -> anyhow::Result<impl Future<Output = ()>> {
    let mut ctrl_c =
        tokio::signal::windows::ctrl_c().context("failed to install Ctrl-C handler")?;
    Ok(async move {
        ctrl_c.recv().await;
    })
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Install the shutdown signal handlers first, so a signal sent during
    // startup is not missed.
    let shutdown = shutdown_signal()?;

    let app = Router::new().route("/", get(index));
    let bind_addr = std::env::var("BIND_ADDR");
    let bind_addr = match bind_addr {
        Ok(ref addr) => addr,
        Err(std::env::VarError::NotPresent) => "127.0.0.1:8080",
        Err(e) => return Err(e).context("invalid BIND_ADDR"),
    };
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("failed to bind {bind_addr}"))?;
    let local_addr = listener
        .local_addr()
        .context("failed to get the listener's local address")?;
    println!("listening on http://{local_addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
        .context("server error")
}

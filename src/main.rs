use axum::{Router, response::Html, routing::get};
use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    view! { <h1>"Hello from microdocodon"</h1> }
}

async fn index() -> Html<String> {
    Html(view! { <App/> }.to_html())
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(index));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    println!("listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

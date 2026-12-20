mod app;
mod routes;

use app::App;
#[tokio::main]
async fn main() {
    const URL: &str = "127.0.0.1:8000";

    let app: App = App::new(URL).await
        .add_router(routes::calculate::router())
        .add_router(routes::hello::router())
        .add_router(routes::add::router())
        .add_router(routes::subtract::router());

    let f = app.start();
    println!("server is running @ {}", URL);
    f.await;
}

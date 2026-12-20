use axum::{
	Router
};

pub struct App {
	app: Router,
	listener: tokio::net::TcpListener
}

impl App {
	pub async fn new(url: &str) -> Self {
		Self{
			app: Router::new(),
			listener: tokio::net::TcpListener::bind(url)
				.await
				.expect("Failed to bind.")
		}
	}

	pub async fn start(self) {
		axum::serve(
			self.listener,
			self.app
		).await
		.expect("Failed to start server");
	}

	pub fn add_router(mut self, router: Router) -> Self {
		self.app = self.app.merge(router);
		self
	}
}

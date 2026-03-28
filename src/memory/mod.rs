mod store;
mod handler;

pub fn run() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create runtime")
        .block_on(handler::serve());
}

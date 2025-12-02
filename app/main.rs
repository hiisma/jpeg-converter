#[macro_use] extern crate rocket;

mod config;
mod routes;
mod http;
mod models;

#[launch]
fn rocket() -> _ {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    rocket::build()
        .attach(config::cors::Cors)
        .mount("/api", routes::api::routes())
        // Serve static files if needed, though Astro dev server handles frontend usually
        // .mount("/", FileServer::from("dist")) 
}

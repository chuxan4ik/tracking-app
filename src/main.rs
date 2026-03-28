#[macro_use] extern crate rocket;

mod db;
mod models;
mod handlers;

use rocket_dyn_templates::Template;
use dotenvy::dotenv;

#[launch]
async fn rocket() -> _ {
    dotenv().ok();

    let pool = db::init_db_pool().await.expect("Failed to create pool");
    db::run_migrations(&pool).await.expect("Migrations failed");

    rocket::build()
        .manage(pool)
        .mount("/", routes![
            handlers::list_deliveries,
            handlers::create_delivery,
            // добавьте остальные маршруты
        ])
        .attach(Template::fairing())
}
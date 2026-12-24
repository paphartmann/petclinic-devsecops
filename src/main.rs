mod models;
mod routes;

#[rocket::launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/", routes::routes())
}

use rocket::serde::json::Json;
use rocket::{Route, get, http::Status, post, put, routes};

use crate::models::{LoginRequest, Owner, OwnerSearchQuery, Pet, Visit};

pub fn routes() -> Vec<Route> {
    routes![
        health,
        login,
        find_owners,
        create_owner,
        get_owner,
        update_owner,
        create_pet,
        get_pet,
        list_visits,
        create_visit,
    ]
}

#[get("/health")]
fn health() -> &'static str {
    "ok"
}

#[post("/api/auth/login", data = "<request>")]
fn login(request: Json<LoginRequest>) -> Status {
    // TODO: implement authentication and role assignment.
    let _ = request;
    Status::NotImplemented
}

#[get("/api/owners?<query..>")]
fn find_owners(query: OwnerSearchQuery) -> Status {
    // TODO: implement owner search by last name.
    let _ = query.last_name;
    Status::NotImplemented
}

#[post("/api/owners", data = "<owner>")]
fn create_owner(owner: Json<Owner>) -> Status {
    // TODO: implement owner creation.
    let _ = owner;
    Status::NotImplemented
}

#[get("/api/owners/<id>")]
fn get_owner(id: i64) -> Status {
    // TODO: implement owner lookup and object authorization.
    let _ = id;
    Status::NotImplemented
}

#[put("/api/owners/<id>", data = "<owner>")]
fn update_owner(id: i64, owner: Json<Owner>) -> Status {
    // TODO: implement owner update and object authorization.
    let _ = (id, owner);
    Status::NotImplemented
}

#[post("/api/owners/<owner_id>/pets", data = "<pet>")]
fn create_pet(owner_id: i64, pet: Json<Pet>) -> Status {
    // TODO: implement pet creation.
    let _ = (owner_id, pet);
    Status::NotImplemented
}

#[get("/api/owners/<owner_id>/pets/<pet_id>")]
fn get_pet(owner_id: i64, pet_id: i64) -> Status {
    // TODO: implement pet lookup and object authorization.
    let _ = (owner_id, pet_id);
    Status::NotImplemented
}

#[get("/api/owners/<owner_id>/pets/<pet_id>/visits")]
fn list_visits(owner_id: i64, pet_id: i64) -> Status {
    // TODO: implement visit listing and object authorization.
    let _ = (owner_id, pet_id);
    Status::NotImplemented
}

#[post("/api/owners/<owner_id>/pets/<pet_id>/visits", data = "<visit>")]
fn create_visit(owner_id: i64, pet_id: i64, visit: Json<Visit>) -> Status {
    // TODO: implement visit creation.
    let _ = (owner_id, pet_id, visit);
    Status::NotImplemented
}

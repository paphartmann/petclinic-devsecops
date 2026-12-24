use serde::{Deserialize, Serialize};
use rocket::form::FromForm;

#[derive(Debug, FromForm)]
pub struct OwnerSearchQuery {
    #[field(name = "lastName")]
    pub last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Owner {
    pub id: Option<i64>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub telephone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pet {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub birth_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Visit {
    pub id: Option<i64>,
    pub date: Option<String>,
    pub description: Option<String>,
}

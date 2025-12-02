use rocket::serde::json::{Json, Value};

#[post("/echo", format = "json", data = "<payload>")]
pub fn echo(payload: Json<Value>) -> Json<Value> {
    payload
}

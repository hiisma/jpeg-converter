use rocket::Route;
use crate::http::controllers::{health_controller, echo_controller};

pub fn routes() -> Vec<Route> {
    routes![
        health_controller::index,
        echo_controller::echo,
    ]
}

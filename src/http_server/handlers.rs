use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::post};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::{
    core::db,
    http_server::{config::CONFIG, jwt},
};

#[derive(Serialize, Deserialize)]
struct PostLogin {
    name: String,
    pwd: String,
}

#[derive(Serialize, Deserialize)]
struct LoginResponse {
    status: bool,
    jwt: String, // if fail, it would be empty
}

impl LoginResponse {
    fn fail() -> LoginResponse {
        LoginResponse {
            status: false,
            jwt: String::new(),
        }
    }

    fn success(jwt: String) -> LoginResponse {
        LoginResponse {
            status: true,
            jwt: jwt,
        }
    }
}

struct AppState {
    db: Mutex<db::Connection>,
}

pub fn router() -> Router {
    let state = Arc::new(AppState {
        db: Mutex::new(db::load().expect("open the database error, please check the database!")),
    });
    Router::new().route("/login", post(login)).with_state(state)
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(playload): Json<PostLogin>,
) -> Json<LoginResponse> {
    if !playload.name.is_empty() {
        let db = state.db.lock().await;
        if let Ok(acc) = db.find_account(playload.name) {
            if acc.password == playload.pwd {
                let secret = {
                    let conf = CONFIG.get().unwrap();
                    conf.jwt_secret.clone()
                };
                if let Ok(jwt_token) = jwt::JWT::create(acc.username, secret).to_string() {
                    return Json(LoginResponse::success(jwt_token));
                }
            }
        }
    }
    Json(LoginResponse::fail())
}

use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, RequestPartsExt, Router,
    extract::{FromRequestParts, State},
    routing::{get, post},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::{
    core::db,
    http_server::{
        config::CONFIG,
        jwt::{self, JWT},
    },
    models::NewNote,
};

struct Claim {
    name: Option<String>,
}

impl<S> FromRequestParts<S> for Claim
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        if let Ok(TypedHeader(Authorization(bearer))) =
            parts.extract::<TypedHeader<Authorization<Bearer>>>().await
        {
            let secret = {
                let conf = CONFIG.get().unwrap();
                conf.jwt_secret.clone()
            };
            if let Ok(sname) = JWT::verify(bearer.token().into(), secret) {
                return Ok(Claim { name: Some(sname) });
            }
        }
        Ok(Claim { name: None })
    }
}
#[derive(Serialize, Deserialize)]
struct LoginPost {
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
    db: Mutex<db::Conn>,
}

pub fn router() -> Router {
    let state = Arc::new(AppState {
        db: Mutex::new(db::load().expect("open the database error, please check the database!")),
    });
    Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
        .route("/new_note", post(new_note))
        .route("/fuck", get(fuck))
        .with_state(state)
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(playload): Json<LoginPost>,
) -> Json<LoginResponse> {
    if playload.name.is_empty() || playload.pwd.is_empty() {
        return Json(LoginResponse::fail());
    }
    if !playload.name.is_empty() {
        let mut db = state.db.lock().await;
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

#[derive(Serialize, Deserialize)]
struct RegisterPost {
    name: String,
    pwd: String,
}

#[derive(Serialize, Deserialize)]
struct RegisterResponse {
    status: bool,
    reason: String,
}

impl RegisterResponse {
    fn success() -> Self {
        Self {
            status: true,
            reason: String::new(),
        }
    }

    fn fail_s(reason: &str) -> Self {
        Self {
            status: false,
            reason: reason.into(),
        }
    }

    fn fail(reason: String) -> Self {
        Self {
            status: false,
            reason: reason,
        }
    }
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(playload): Json<RegisterPost>,
) -> Json<RegisterResponse> {
    if playload.name.is_empty() || playload.pwd.is_empty(){
        return Json(RegisterResponse::fail_s("the user name and password can't be empty"))
    }
    let mut db = state.db.lock().await;
    if let Ok(_) = db.find_account(playload.name.clone()) {
        Json(RegisterResponse::fail_s(
            "The user has been already registered!",
        ))
    } else {
        let res = db.create_account(playload.name, playload.pwd);
        match res {
            Ok(_) => return Json(RegisterResponse::success()),
            Err(e) => return Json(RegisterResponse::fail(e.to_string())),
        }
    }
}

async fn fuck(State(_state): State<Arc<AppState>>, claim: Claim) -> String {
    match claim.name {
        Some(name) => format!("fuck {}", name),
        None => format!("fuck no name!"),
    }
}

#[derive(Serialize, Deserialize)]
struct NewNotePost {
    name: String,
    content: String,
}

#[derive(Serialize, Deserialize)]
struct NewNoteResponse {
    status: bool,
    id: i32,
}

async fn new_note(
    State(_state): State<Arc<AppState>>,
    claim: Claim,
    Json(playload): Json<NewNotePost>,
) -> Json<NewNoteResponse> {
    if let Some(name) = claim.name {
        let mut db = _state.db.lock().await;
        let res = db.new_note(NewNote {
            author: name,
            title: playload.name,
            date: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
            body: playload.content,
        });

        if res.is_err() {
            return Json(NewNoteResponse{
                status: false,
                id: -1,
            })
        }else{
            return Json(NewNoteResponse{
                status: true,
                id: res.unwrap(),
            })
        }
    }
    Json(NewNoteResponse{
        status: false,
        id: -1,
    })
}

use crate::schema::{account, note};
use diesel::prelude::*;

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::schema::account)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Account {
    pub id: i32,
    pub username: String,
    pub password: String,
}

#[derive(Insertable)]
#[diesel(table_name = account)]
pub struct NewAccount {
    pub username: String,
    pub password: String,
}
/*
CREATE TABLE note (
    id          INTEGER PRIMARY KEY,
    author      VARCHAR NOT NULL,
    title       VARCHAR NOT NULL,
    date        INTEGER NOT NULL,
    body        TEXT NOT NULL
)
*/
#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::schema::note)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Note {
    pub id: i32,
    pub author: String,
    pub title: String,
    pub date: i64,
    pub body: String,
}

#[derive(Insertable)]
#[diesel(table_name = note)]
pub struct NewNote {
    pub author: String,
    pub title: String,
    pub date: i64,
    pub body: String,
}

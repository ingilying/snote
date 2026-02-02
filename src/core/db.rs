use crate::{models::*, schema::note};
use diesel::prelude::*;
use dotenvy::dotenv;
use std::env;

pub struct Conn {
    conn: SqliteConnection,
}

#[derive(Debug, Clone)]
pub enum DBError {
    DBPathNotFound,
    ConnectFailed,
    FindError,
    InsertError,
}

impl std::error::Error for DBError {}

impl std::fmt::Display for DBError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Database error: {:?}", self)
    }
}

impl Conn {
    pub fn open() -> Result<Self, DBError> {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").map_err(|_| DBError::DBPathNotFound)?;
        let conn =
            SqliteConnection::establish(&database_url).map_err(|_| DBError::ConnectFailed)?;
        Ok(Conn { conn: conn })
    }

    pub fn initialize_tables(&self) -> Result<(), DBError> {
        Ok(())
    }

    pub fn find_account(&mut self, uname: String) -> Result<Account, DBError> {
        use crate::schema::account::dsl::*;

        let mut user = account
            .filter(username.eq(uname))
            .order(id)
            .limit(1)
            .select(Account::as_select())
            .load(&mut self.conn)
            .map_err(|_| DBError::FindError)?;
        if user.is_empty() {
            return Err(DBError::FindError);
        }
        Ok(user.remove(0))
    }

    pub fn create_account(&mut self, user: String, pwd: String) -> Result<(), DBError> {
        use crate::schema::account;

        let new_account = NewAccount {
            username: user,
            password: pwd,
        };
        diesel::insert_into(account::table)
            .values(&new_account)
            .returning(Account::as_returning())
            .get_results(&mut self.conn)
            .map_err(|_| DBError::InsertError)?;
        Ok(())
    }

    pub fn get_notes(&mut self, user: String) -> Result<Vec<Note>, DBError> {
        use crate::schema::note::dsl::*;

        let res = note
            .filter(author.eq(user))
            .order(date)
            .select(Note::as_select())
            .load(&mut self.conn)
            .map_err(|_| DBError::FindError)?;
        Ok(res)
    }

    pub fn new_note(&mut self, nnote: NewNote) -> Result<i32,DBError> {
        let res = diesel::insert_into(note::table)
            .values(&nnote)
            .returning(Note::as_returning())
            .get_results(&mut self.conn)
            .map_err(|_| DBError::InsertError)?;
        let row = res.get(0).unwrap();
        Ok(row.id)
    }
}

// load and initialize the database
pub fn load() -> Result<Conn, Box<dyn std::error::Error>> {
    if !std::fs::exists("./data/")? {
        std::fs::create_dir("./data")?;
    }
    let conn = Conn::open()?;
    Ok(conn)
}

use rusqlite::Connection as SqliteConnection;

pub struct Connection {
    pub conn_path: String,
    pub conn: SqliteConnection,
}

pub struct Account {
    pub id: i32,
    pub username: String,
    pub password: String,
}

impl Account {
    pub fn new(username: String, password: String) -> Account {
        Account {
            id: 0,
            username,
            password,
        }
    }
}

impl Connection {
    pub fn open(path: &str) -> Result<Self, rusqlite::Error> {
        Ok(Connection {
            conn_path: path.to_string(),
            conn: SqliteConnection::open(path)?,
        })
    }

    pub fn initialize_tables(&self) -> Result<(), rusqlite::Error> {
        //account table
        if !self.conn.table_exists(None, "account")? {
            self.conn.execute(
                "CREATE TABLE account (
                    id          INTEGER PRIMARY KEY,
                    username    TEXT NOT NULL,
                    password    TEXT NOT NULL
                )",
                [],
            )?;
        }
        Ok(())
    }

    pub fn find_account(&self, name: String) -> Result<Account, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT * from account where username=?")?;
        let account_iter = stmt.query_map([name], |row| {
            Ok(Account {
                id: row.get(0)?,
                username: row.get(1)?,
                password: row.get(2)?,
            })
        })?;
        for i in account_iter {
            // only return the first one
            return Ok(i?);
        }
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }

    pub fn create_account(&self, account: Account) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO account (username, password) VALUES(?1, ?2)",
            (account.username, account.password),
        )?;
        Ok(())
    }
}

// load and initialize the database
pub fn load() -> Result<Connection, Box<dyn std::error::Error>> {
    if !std::fs::exists("./data/")? {
        std::fs::create_dir("./data")?;
    }
    let conn = Connection::open("./data/main.db")?;
    conn.initialize_tables()?;
    Ok(conn)
}

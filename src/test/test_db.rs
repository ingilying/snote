use crate::core::db::{self, Account};

#[test]
fn db_test() {
    let conn = db::load().unwrap();
    conn.create_account(Account {
        id: 0,
        username: String::from("test1"),
        password: String::from("IKUN666666"),
    })
    .unwrap();
    let acc = conn.find_account(String::from("test1")).unwrap();
    assert_eq!(acc.username, String::from("test1"));
    assert_eq!(acc.password, String::from("IKUN666666"));
}

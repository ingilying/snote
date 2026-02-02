// @generated automatically by Diesel CLI.

diesel::table! {
    account (id) {
        id -> Integer,
        username -> Text,
        password -> Text,
    }
}

diesel::table! {
    note (id) {
        id -> Integer,
        author -> Text,
        title -> Text,
        date -> BigInt,
        body -> Text,
    }
}

diesel::allow_tables_to_appear_in_same_query!(account, note,);

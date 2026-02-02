-- Your SQL goes here
CREATE TABLE account (
    id          INTEGER NOT NULL PRIMARY KEY,
    username    TEXT NOT NULL,
    password    TEXT NOT NULL
);
CREATE TABLE note (
    id          INTEGER NOT NULL PRIMARY KEY,
    author      VARCHAR NOT NULL,
    title       VARCHAR NOT NULL,
    date        UNSIGNED BIG INT NOT NULL,
    body        TEXT NOT NULL
);

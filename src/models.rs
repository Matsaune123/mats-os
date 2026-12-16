use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewPost {
    pub title: String,
    pub date: String,
    pub timestamp: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Post {
    pub id: usize,
    pub title: String,
    pub date: String,
    pub timestamp: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoginPayload {
    pub user: String,
    pub pass: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Player {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub color: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HighScore {
    pub username: String,
    pub score: u8,
}

#[derive(Deserialize)]
pub struct HighScorePayload {
    pub username: String,
    pub score: u8,
}

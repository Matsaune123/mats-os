use actix::prelude::*;
use actix_files::Files;
use actix_web::{
    cookie::{Cookie, SameSite},
    get, post, web, App, Error, HttpRequest, HttpResponse, HttpServer, Responder,
};
use actix_web_actors::ws;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::fs;

type Sessions = Arc<Mutex<HashMap<String, bool>>>;
type WritingFlag = Arc<Mutex<bool>>;

#[derive(Message)]
#[rtype(result = "()")]
struct WsMessage(pub String);

struct ChatServer {
    sessions: HashMap<usize, Recipient<WsMessage>>,
    players: HashMap<String, Player>,
    rng: usize,
}

impl ChatServer {
    fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            players: HashMap::new(),
            rng: 0,
        }
    }
}

impl Actor for ChatServer {
    type Context = Context<Self>;
}

#[derive(Message)]
#[rtype(result = "usize")]
struct Connect {
    addr: Recipient<WsMessage>,
}

#[derive(Message)]
#[rtype(result = "()")]
struct Disconnect {
    id: usize,
    player_id: Option<String>,
}

#[derive(Message)]
#[rtype(result = "()")]
struct Broadcast {
    msg: String,
}

impl Handler<Connect> for ChatServer {
    type Result = usize;

    fn handle(&mut self, msg: Connect, _ctx: &mut Context<Self>) -> Self::Result {
        self.rng = self.rng.wrapping_add(1);
        let id = self.rng;
        self.sessions.insert(id, msg.addr);
        id
    }
}

impl Handler<Disconnect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _ctx: &mut Context<Self>) {
        self.sessions.remove(&msg.id);
        if let Some(pid) = msg.player_id {
            self.players.remove(&pid);
            let broadcast_msg = match serde_json::json!({
                "type": "playerDisconnected",
                "id": pid
            })
            .to_string() {
                s => s,
            };

            for recp in self.sessions.values() {
                let _ = recp.do_send(WsMessage(broadcast_msg.clone()));
            }
        }
    }
}

impl Handler<Broadcast> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Broadcast, _ctx: &mut Context<Self>) {
        for recp in self.sessions.values() {
            let _ = recp.do_send(WsMessage(msg.msg.clone()));
        }
    }
}

#[derive(Message)]
#[rtype(result = "()")]
struct SetPlayer {
    player: Player,
}

impl Handler<SetPlayer> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: SetPlayer, _ctx: &mut Context<Self>) {
        if self.players.get(&msg.player.id) == Some(&msg.player) {
            return;
        }

        self.players.insert(msg.player.id.clone(), msg.player);

        let serialized_players = match serde_json::json!({
            "type": "currentPlayers",
            "players": self.players
        })
        .to_string() {
            s => s,
        };

        for recp in self.sessions.values() {
            let _ = recp.do_send(WsMessage(serialized_players.clone()));
        }
    }
}

#[derive(Clone)]
struct AppState {
    sessions: Sessions,
    is_writing: WritingFlag,
    posts_path: String,
    highscores: Arc<Mutex<HashMap<String, HighScore>>>,
    highscores_path: String,
    chat_addr: Addr<ChatServer>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct NewPost {
    title: String,
    date: String,
    timestamp: String,
    content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Post {
    id: usize,
    title: String,
    date: String,
    timestamp: String,
    content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct LoginPayload {
    user: String,
    pass: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Player {
    id: String,
    x: i32,
    y: i32,
    name: String,
    color: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct HighScore {
    username: String,
    score: u8,
}

#[derive(Deserialize)]
struct HighScorePayload {
    username: String,
    score: u8,
}

fn is_valid_username(username: &str) -> bool {
    let bytes = username.as_bytes();
    (3..=20).contains(&bytes.len())
        && bytes[0].is_ascii_alphabetic()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

fn record_highscore(
    highscores: &mut HashMap<String, HighScore>,
    highscore: HighScore,
) -> bool {
    let key = highscore.username.to_ascii_lowercase();
    if highscores
        .get(&key)
        .is_some_and(|existing| existing.score >= highscore.score)
    {
        return false;
    }

    highscores.insert(key, highscore);
    true
}

fn load_highscores(path: &std::path::Path) -> std::io::Result<HashMap<String, HighScore>> {
    let contents = match std::fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HashMap::new());
        }
        Err(error) => return Err(error),
    };

    let saved: Vec<HighScore> = serde_json::from_str(&contents)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let mut highscores: HashMap<String, HighScore> = HashMap::new();

    for highscore in saved {
        if !is_valid_username(&highscore.username) || highscore.score > 100 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "highscore file contains an invalid entry",
            ));
        }

        let key = highscore.username.to_ascii_lowercase();
        match highscores.get_mut(&key) {
            Some(existing) if highscore.score > existing.score => {
                *existing = highscore;
            }
            Some(_) => {}
            None => {
                highscores.insert(key, highscore);
            }
        }
    }

    Ok(highscores)
}

fn sort_highscores(mut highscores: Vec<HighScore>) -> Vec<HighScore> {
    highscores.sort_by(|left, right| {
        right.score.cmp(&left.score).then_with(|| {
            left.username
                .to_ascii_lowercase()
                .cmp(&right.username.to_ascii_lowercase())
        })
    });
    highscores
}

fn persist_highscores(
    path: &str,
    highscores: &HashMap<String, HighScore>,
) -> std::io::Result<()> {
    let sorted = sort_highscores(highscores.values().cloned().collect());
    let serialized = serde_json::to_string_pretty(&sorted)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let temporary_path = format!("{path}.tmp");
    std::fs::write(&temporary_path, serialized)?;
    if let Err(error) = std::fs::rename(&temporary_path, path) {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(error);
    }

    Ok(())
}

#[get("/api/loading/highscores")]
async fn get_highscores(data: web::Data<AppState>) -> impl Responder {
    let highscores = match data.highscores.lock() {
        Ok(highscores) => highscores,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Highscore cache unavailable"}));
        }
    };

    let mut sorted = sort_highscores(highscores.values().cloned().collect());
    sorted.truncate(10);

    HttpResponse::Ok().json(sorted)
}

#[post("/api/loading/highscores")]
async fn save_highscore(
    data: web::Data<AppState>,
    payload: web::Json<HighScorePayload>,
) -> impl Responder {
    let payload = payload.into_inner();
    if !is_valid_username(&payload.username) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Username must be 3-20 characters, start with a letter, and contain only letters, numbers, or underscores"
        }));
    }
    if payload.score > 100 {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({"error": "Score must be between 0 and 100"}));
    }

    let mut highscores = match data.highscores.lock() {
        Ok(highscores) => highscores,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Highscore cache unavailable"}));
        }
    };

    let highscore = HighScore {
        username: payload.username,
        score: payload.score,
    };
    let mut updated_highscores = highscores.clone();
    if !record_highscore(&mut updated_highscores, highscore.clone()) {
        let Some(existing) = updated_highscores.get(&highscore.username.to_ascii_lowercase()) else {
            eprintln!("Recorded high score was missing from the updated score list");
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Could not read high score"}));
        };
        return HttpResponse::Ok().json(serde_json::json!({
            "success": true,
            "updated": false,
            "highscore": existing
        }));
    }

    if let Err(error) = persist_highscores(&data.highscores_path, &updated_highscores) {
        eprintln!("Failed to persist high scores: {error}");
        return HttpResponse::InternalServerError()
            .json(serde_json::json!({"error": "Could not save high score"}));
    }

    *highscores = updated_highscores;
    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "updated": true,
        "highscore": highscore
    }))
}

fn escape_html(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '\'' => "&#39;".to_string(),
            '"' => "&quot;".to_string(),
            other => other.to_string(),
        })
        .collect()
}

fn is_valid_hex_color(color: &str) -> bool {
    color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[post("/api/login")]
async fn login(data: web::Data<AppState>, payload: web::Json<LoginPayload>) -> impl Responder {
    let admin_user = match std::env::var("ADMIN_USER") {
        Ok(v) => v,
        Err(_) => String::new(),
    };
    let admin_pass = match std::env::var("ADMIN_PASS") {
        Ok(v) => v,
        Err(_) => String::new(),
    };

    if !admin_user.is_empty() && payload.user == admin_user && payload.pass == admin_pass {
        let mut buf = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut buf);
        let token = hex::encode(buf);

        if let Ok(mut sessions) = data.sessions.lock() {
            sessions.insert(token.clone(), true);
        } else {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "success": false,
                "error": "Session store unavailable"
            }));
        }

        let cookie = Cookie::build("session", token)
            .http_only(true)
            .same_site(SameSite::Strict)
            .finish();

        return HttpResponse::Ok().cookie(cookie).json(serde_json::json!({"success": true}));
    }

    HttpResponse::Unauthorized().json(serde_json::json!({"success": false}))
}

#[post("/api/logout")]
async fn logout(data: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    if let Some(cookie) = req.cookie("session") {
        let token = cookie.value().to_string();
        if let Ok(mut sessions) = data.sessions.lock() {
            sessions.remove(&token);
        }
    }

    let cookie = Cookie::build("session", "")
        .http_only(true)
        .same_site(SameSite::Strict)
        .finish();
    HttpResponse::Ok().cookie(cookie).json(serde_json::json!({"success": true}))
}

#[get("/api/checksession")]
async fn checksession(data: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    let logged_in = match req.cookie("session") {
        Some(cookie) => {
            let token = cookie.value();
            match data.sessions.lock() {
                Ok(sessions) => sessions.contains_key(token),
                Err(_) => false,
            }
        }
        None => false,
    };

    HttpResponse::Ok().json(serde_json::json!({"loggedIn": logged_in}))
}

#[post("/api/newpost")]
async fn newpost(
    data: web::Data<AppState>,
    req: HttpRequest,
    payload: web::Json<NewPost>,
) -> impl Responder {
    let token = match req.cookie("session") {
        Some(c) => Some(c.value().to_string()),
        None => None,
    };

    let is_authorized = match token.as_ref() {
        Some(token_value) => match data.sessions.lock() {
            Ok(sessions) => sessions.contains_key(token_value),
            Err(_) => false,
        },
        None => false,
    };

    if !is_authorized {
        return HttpResponse::Forbidden().json(serde_json::json!({"error": "Access denied"}));
    }

    let write_lock = match data.is_writing.lock() {
        Ok(mut writing) => {
            if *writing {
                return HttpResponse::ServiceUnavailable().json(serde_json::json!({
                    "error": "Database locked. Try again in a second."
                }));
            }
            *writing = true;
            true
        }
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Post storage lock unavailable"
            }));
        }
    };

    let posts_path = data.posts_path.clone();
    let post = payload.into_inner();
    let result = async move {
        let content = fs::read_to_string(&posts_path)
            .await
            .map_err(|error| format!("Could not read existing posts: {error}"))?;
        let mut posts: Vec<Post> = serde_json::from_str(&content)
            .map_err(|error| format!("Existing posts contain invalid JSON: {error}"))?;

        let new_post = Post {
            id: posts.len() + 1,
            title: escape_html(&post.title),
            date: escape_html(&post.date),
            timestamp: post.timestamp.to_string(),
            content: escape_html(&post.content),
        };

        posts.push(new_post.clone());

        let serialized = serde_json::to_string_pretty(&posts)
            .map_err(|error| format!("Could not serialize posts: {error}"))?;
        let temporary_path = format!("{posts_path}.tmp");
        if let Err(error) = fs::write(&temporary_path, serialized).await {
            if let Err(cleanup_error) = fs::remove_file(&temporary_path).await {
                if cleanup_error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("Could not clean up temporary posts file: {cleanup_error}");
                }
            }
            return Err(format!("Could not write temporary posts file: {error}"));
        }

        if let Err(error) = fs::rename(&temporary_path, &posts_path).await {
            if let Err(cleanup_error) = fs::remove_file(&temporary_path).await {
                if cleanup_error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("Could not clean up temporary posts file: {cleanup_error}");
                }
            }
            return Err(format!("Could not replace posts file: {error}"));
        }

        Ok::<Post, String>(new_post)
    }
    .await;

    if write_lock {
        if let Ok(mut writing) = data.is_writing.lock() {
            *writing = false;
        }
    }

    match result {
        Ok(p) => HttpResponse::Ok().json(serde_json::json!({"success": true, "post": p})),
        Err(error) => {
            eprintln!("Failed to publish blog post: {error}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Server failure while writing to file"
            }))
        }
    }
}

#[get("/api/posts")]
async fn get_posts(data: web::Data<AppState>) -> impl Responder {
    match fs::read_to_string(&data.posts_path).await {
        Ok(s) => HttpResponse::Ok().content_type("application/json").body(s),
        Err(_) => HttpResponse::InternalServerError()
            .json(serde_json::json!({"error": "Could not read posts"})),
    }
}

#[get("/md/{filename}")]
async fn serve_markdown(path: web::Path<String>) -> impl Responder {
    let filename = path.into_inner();

    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return HttpResponse::BadRequest().body("Ugyldig filnavn");
    }

    let file_path = format!("public/md/{}", filename);

    match fs::read_to_string(&file_path).await {
        Ok(content) => {
            // Konfigurer markdown-opsjoner
            let mut options = pulldown_cmark::Options::empty();
            options.insert(pulldown_cmark::Options::ENABLE_TABLES);
            options.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
            options.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
            options.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
            options.insert(pulldown_cmark::Options::ENABLE_SMART_PUNCTUATION);

            let parser = pulldown_cmark::Parser::new_ext(&content, options);
            let mut html_output = String::new();
            pulldown_cmark::html::push_html(&mut html_output, parser);

            HttpResponse::Ok()
                .content_type("text/html; charset=utf-8")
                .body(format!(
                    "<!DOCTYPE html><html lang=\"no\"><head><meta charset=\"UTF-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\"><title>{}</title><style>body{{font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif; max-width: 800px; margin: 40px auto; padding: 0 20px; line-height: 1.6; color: #333; background: #fdfdfd;}} h1, h2, h3 {{ color: #111; margin-top: 1.5em; }} pre {{ background: #f4f4f4; padding: 15px; border-radius: 5px; overflow-x: auto; border: 1px solid #ddd; }} code {{ background: #f4f4f4; padding: 2px 4px; border-radius: 3px; font-size: 0.9em; }} blockquote {{ border-left: 4px solid #ccc; margin: 0; padding-left: 16px; color: #666; font-style: italic; }} img {{ max-width: 100%; }} table {{ border-collapse: collapse; width: 100%; margin: 20px 0; }} th, td {{ border: 1px solid #ddd; padding: 8px; text-align: left; }} th {{ background-color: #f8f8f8; }}</style></head><body>{}</body></html>",
                    filename, html_output
                ))
        }
        Err(_) => HttpResponse::NotFound().body("Filen ble ikke funnet"),
    }
}

async fn ws_index(
    req: HttpRequest,
    stream: web::Payload,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let srv = WsSession::new(data.chat_addr.clone());
    ws::start(srv, &req, stream)
}

struct WsSession {
    id: usize,
    player_id: String,
    chat_addr: Addr<ChatServer>,
}

impl WsSession {
    fn new(chat_addr: Addr<ChatServer>) -> Self {
        Self {
            id: 0,
            player_id: uuid::Uuid::new_v4().to_string(),
            chat_addr,
        }
    }
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        let addr = ctx.address();
        let recip = addr.recipient::<WsMessage>();
        let chat = self.chat_addr.clone();

        let init_msg = match serde_json::json!({
            "type": "init",
            "id": self.player_id
        })
        .to_string() {
            s => s,
        };

        ctx.text(init_msg);

        async move { chat.send(Connect { addr: recip }).await }
            .into_actor(self)
            .then(|res, act, ctx| {
                match res {
                    Ok(id) => {
                        act.id = id;
                        let player = Player {
                            id: act.player_id.clone(),
                            x: 400,
                            y: 250,
                            name: "Anonymous".to_string(),
                            color: "#0076ff".to_string(),
                        };
                        act.chat_addr.do_send(SetPlayer { player });
                    }
                    Err(_) => {
                        ctx.stop();
                    }
                }
                async {}.into_actor(act)
            })
            .wait(ctx);
    }

    fn stopped(&mut self, _ctx: &mut Self::Context) {
        let _ = self.chat_addr.do_send(Disconnect {
            id: self.id,
            player_id: Some(self.player_id.clone()),
        });
    }
}

impl Handler<WsMessage> for WsSession {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.text(msg.0);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut ws::WebsocketContext<Self>) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(t) = v.get("type").and_then(|x| x.as_str()) {
                        match t {
                            "join" | "movement" => {
                                let x = match v.get("x").and_then(|x| x.as_i64()) {
                                    Some(val) => val as i32,
                                    None => 400,
                                };
                                let y = match v.get("y").and_then(|y| y.as_i64()) {
                                    Some(val) => val as i32,
                                    None => 250,
                                };
                                let name = match v.get("name").and_then(|n| n.as_str()) {
                                    Some(n) => n,
                                    None => "Anonymous",
                                };
                                let color = match v.get("color").and_then(|c| c.as_str()) {
                                    Some(c) => c,
                                    None => "#0076ff",
                                };

                                let clean_name = escape_html(name);
                                let clean_color = if is_valid_hex_color(color) {
                                    color.to_string()
                                } else {
                                    "#0076ff".to_string()
                                };

                                let player = Player {
                                    id: self.player_id.clone(),
                                    x: x.clamp(20, 780),
                                    y: y.clamp(20, 480),
                                    name: clean_name.chars().take(21).collect(),
                                    color: clean_color,
                                };
                                self.chat_addr.do_send(SetPlayer { player });
                            }
                            "chatMessage" => {
                                if let Some(msgv) = v.get("msg").and_then(|m| m.as_str()) {
                                    let clean = escape_html(msgv);
                                    if !clean.is_empty() {
                                        if let Ok(mjson) = serde_json::to_string(&serde_json::json!({
                                            "type": "chatMessage",
                                            "id": self.player_id,
                                            "msg": clean
                                        })) {
                                            self.chat_addr.do_send(Broadcast { msg: mjson });
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(ws::Message::Ping(msg)) => ctx.pong(&msg),
            Ok(ws::Message::Close(_)) => ctx.stop(),
            _ => {}
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let data_dir = std::env::current_dir()?;
    let posts_path = data_dir.join("posts.json");
    let posts_path = posts_path.to_string_lossy().to_string();
    let highscores_path = data_dir.join("highscores.json");
    let highscores = load_highscores(&highscores_path)?;
    let highscores_path = highscores_path.to_string_lossy().to_string();

    let chat_srv = ChatServer::new().start();

    let state = AppState {
        sessions: Arc::new(Mutex::new(HashMap::new())),
        is_writing: Arc::new(Mutex::new(false)),
        posts_path,
        highscores: Arc::new(Mutex::new(highscores)),
        highscores_path,
        chat_addr: chat_srv,
    };

    HttpServer::new(move || {
        App::new()
        .app_data(web::Data::new(state.clone()))
        .service(login)
        .service(logout)
        .service(checksession)
        .service(newpost)
        .service(get_posts)
        .service(get_highscores)
        .service(save_highscore)
        .service(serve_markdown)
        .route("/ws/", web::get().to(ws_index))
            .service(Files::new("/", "public").index_file("index.html"))
    })
    .bind(("0.0.0.0", 10000))?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn username_validation_enforces_format() {
        assert!(is_valid_username("Mats_123"));
        assert!(is_valid_username("A12"));
        assert!(!is_valid_username("ab"));
        assert!(!is_valid_username("1Mats"));
        assert!(!is_valid_username("Mats Name"));
        assert!(!is_valid_username("Måns"));
        assert!(!is_valid_username("abcdefghijklmnopqrstu"));
    }

    #[test]
    fn usernames_keep_only_the_best_score_case_insensitively() {
        let mut highscores = HashMap::new();
        assert!(record_highscore(
            &mut highscores,
            HighScore {
                username: "Mats".to_string(),
                score: 40,
            }
        ));
        assert!(!record_highscore(
            &mut highscores,
            HighScore {
                username: "MATS".to_string(),
                score: 35,
            }
        ));
        assert!(record_highscore(
            &mut highscores,
            HighScore {
                username: "mats".to_string(),
                score: 75,
            }
        ));

        assert_eq!(highscores.len(), 1);
        assert_eq!(highscores["mats"].score, 75);
    }

    #[actix_web::test]
    async fn newpost_does_not_overwrite_invalid_posts_json() -> TestResult {
        use actix_web::{http::StatusCode, test};

        let path =
            std::env::temp_dir().join(format!("mats-os-posts-{}.json", uuid::Uuid::new_v4()));
        let original_content = "{invalid json";
        std::fs::write(&path, original_content)?;

        let mut sessions = HashMap::new();
        sessions.insert("test-session".to_string(), true);
        let state = AppState {
            sessions: Arc::new(Mutex::new(sessions)),
            is_writing: Arc::new(Mutex::new(false)),
            posts_path: path.to_string_lossy().to_string(),
            highscores: Arc::new(Mutex::new(HashMap::new())),
            highscores_path: String::new(),
            chat_addr: ChatServer::new().start(),
        };
        let app =
            test::init_service(App::new().app_data(web::Data::new(state)).service(newpost)).await;

        let request = test::TestRequest::post()
            .uri("/api/newpost")
            .cookie(Cookie::new("session", "test-session"))
            .set_json(serde_json::json!({
                "title": "Test",
                "date": "2026-12-29",
                "timestamp": "1798560000",
                "content": "Post content"
            }))
            .to_request();
        let response = test::call_service(&app, request).await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(std::fs::read_to_string(&path)?, original_content);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[actix_web::test]
    async fn highscore_api_validates_and_persists_best_scores() -> TestResult {
        use actix_web::{http::StatusCode, test};

        let path = std::env::temp_dir().join(format!(
            "mats-os-highscores-{}.json",
            uuid::Uuid::new_v4()
        ));
        let state = AppState {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            is_writing: Arc::new(Mutex::new(false)),
            posts_path: String::new(),
            highscores: Arc::new(Mutex::new(HashMap::new())),
            highscores_path: path.to_string_lossy().to_string(),
            chat_addr: ChatServer::new().start(),
        };
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(state))
                .service(get_highscores)
                .service(save_highscore),
        )
        .await;

        let invalid_request = test::TestRequest::post()
            .uri("/api/loading/highscores")
            .set_json(serde_json::json!({"username": "bad name", "score": 50}))
            .to_request();
        let response = test::call_service(&app, invalid_request).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        for score in [50, 25] {
            let request = test::TestRequest::post()
                .uri("/api/loading/highscores")
                .set_json(serde_json::json!({"username": "Mats", "score": score}))
                .to_request();
            let response = test::call_service(&app, request).await;
            assert_eq!(response.status(), StatusCode::OK);
        }

        let request = test::TestRequest::get()
            .uri("/api/loading/highscores")
            .to_request();
        let response = test::call_service(&app, request).await;
        let scores: Vec<HighScore> = test::read_body_json(response).await;
        assert_eq!(scores.len(), 1);
        assert_eq!(scores[0].score, 50);

        let persisted = std::fs::read_to_string(&path)?;
        let persisted_scores: Vec<HighScore> = serde_json::from_str(&persisted)?;
        assert_eq!(persisted_scores.len(), 1);
        assert_eq!(persisted_scores[0].score, 50);
        std::fs::remove_file(path)?;
        Ok(())
    }
}


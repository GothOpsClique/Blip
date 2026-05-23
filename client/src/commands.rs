use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use serde_json::Value;
use tokio::time::{sleep, Duration};

use crate::session::Session;

fn fmt_timestamp(ts: i64) -> String {
    let secs = ts / 1000;
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "?".to_string())
}

fn get_str<'a>(obj: &'a Value, key: &str) -> &'a str {
    obj.get(key).and_then(|v| v.as_str()).unwrap_or("?")
}

fn array<'a>(val: &'a Value, key: &str) -> &'a [Value] {
    val[key].as_array().map(|a| a.as_slice()).unwrap_or(&[])
}

pub async fn cmd_register(session: &Session, username: &str) {
    let q = format!(
        "mutation {{ createUser(username: \"{username}\") {{ id username }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let user = &data["createUser"];
            let id = get_str(user, "id").to_string();
            println!("Registered as {} ({id})", get_str(user, "username"));
            session.set_user_id(id).await;
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_me(session: &Session) {
    let id = match session.user_id().await {
        Ok(id) => id,
        Err(msg) => {
            println!("{msg}");
            return;
        }
    };
    let q = format!("query {{ user(id: \"{id}\") {{ id username }} }}");
    match session.query(&q).await {
        Ok(data) => {
            let user = &data["user"];
            if user.is_null() {
                println!("User '{id}' not found on server");
            } else {
                println!("{} ({id})", get_str(user, "username"));
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_users(session: &Session) {
    match session.query("query { users { id username } }").await {
        Ok(data) => {
            let users = array(&data, "users");
            if users.is_empty() {
                println!("  (no users)");
                return;
            }
            println!("{:<38}  username", "id");
            println!("{}", "-".repeat(52));
            for u in users {
                println!("{:<38}  {}", get_str(u, "id"), get_str(u, "username"));
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_guilds(session: &Session) {
    match session
        .query("query { guilds { id name ownerId } }")
        .await
    {
        Ok(data) => {
            let guilds = array(&data, "guilds");
            if guilds.is_empty() {
                println!("  (no guilds)");
                return;
            }
            println!("{:<38}  {:<20}  owner", "id", "name");
            println!("{}", "-".repeat(70));
            for g in guilds {
                println!(
                    "{:<38}  {:<20}  {}",
                    get_str(g, "id"),
                    get_str(g, "name"),
                    get_str(g, "ownerId")
                );
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_guild(session: &Session, id: &str) {
    let q = format!(
        "query {{ guild(id: \"{id}\") {{ id name ownerId channels {{ id name }} }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let guild = &data["guild"];
            if guild.is_null() {
                println!("Guild '{id}' not found");
                return;
            }
            println!("{} ({})", get_str(guild, "name"), id);
            println!("Owner: {}", get_str(guild, "ownerId"));

            let channels = array(guild, "channels");
            if channels.is_empty() {
                println!("\n  No channels");
            } else {
                println!("\n  Channels:");
                for c in channels {
                    println!("    {:<38}  {}", get_str(c, "id"), get_str(c, "name"));
                }
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_channels(session: &Session, guild_id: &str) {
    let q = format!(
        "query {{ channels(guildId: \"{guild_id}\") {{ id name }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let channels = array(&data, "channels");
            if channels.is_empty() {
                println!("  (no channels)");
                return;
            }
            println!("{:<38}  name", "id");
            println!("{}", "-".repeat(52));
            for c in channels {
                println!("{:<38}  {}", get_str(c, "id"), get_str(c, "name"));
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_create_guild(session: &Session, name: &str) {
    let owner_id = match session.user_id().await {
        Ok(id) => id,
        Err(msg) => {
            println!("{msg}");
            return;
        }
    };
    let q = format!(
        "mutation {{ createGuild(name: \"{name}\", ownerId: \"{owner_id}\") {{ id name ownerId }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let guild = &data["createGuild"];
            println!(
                "Created guild: {} ({})",
                get_str(guild, "name"),
                get_str(guild, "id")
            );
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_create_channel(session: &Session, guild_id: &str, name: &str) {
    let q = format!(
        "mutation {{ createChannel(guildId: \"{guild_id}\", name: \"{name}\") {{ id name }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let channel = &data["createChannel"];
            println!(
                "Created channel: {} ({})",
                get_str(channel, "name"),
                get_str(channel, "id")
            );
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_messages(session: &Session, channel_id: &str) {
    let q = format!(
        "query {{ messages(channelId: \"{channel_id}\") {{ id authorId content timestamp }} }}"
    );
    match session.query(&q).await {
        Ok(data) => {
            let msgs = array(&data, "messages");
            if msgs.is_empty() {
                println!("  (no messages)");
                return;
            }
            for msg in msgs {
                let ts = msg["timestamp"].as_i64().unwrap_or(0);
                println!(
                    "[{}] <{}> {}",
                    fmt_timestamp(ts),
                    get_str(msg, "authorId"),
                    get_str(msg, "content")
                );
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_send(session: &Session, channel_id: &str, content: &str) {
    let author_id = match session.user_id().await {
        Ok(id) => id,
        Err(msg) => {
            println!("{msg}");
            return;
        }
    };

    let q = format!(
        "query {{ channel(id: \"{channel_id}\") {{ guildId }} }}"
    );
    let guild_id = match session.query(&q).await {
        Ok(data) => data["channel"]["guildId"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        Err(_) => String::new(),
    };

    let q = format!(
        "mutation {{ sendMessage(channelId: \"{channel_id}\", authorId: \"{author_id}\", guildId: \"{guild_id}\", content: \"{}\") {{ id content timestamp }} }}",
        content.replace('\\', "\\\\").replace('"', "\\\"")
    );
    match session.query(&q).await {
        Ok(data) => {
            let msg = &data["sendMessage"];
            println!("Sent (id: {})", get_str(msg, "id"));
        }
        Err(e) => println!("Error: {e}"),
    }
}

pub async fn cmd_delete(session: &Session, message_id: &str) {
    let q = format!("mutation {{ deleteMessage(id: \"{message_id}\") }}");
    match session.query(&q).await {
        Ok(data) => {
            if data["deleteMessage"].as_bool().unwrap_or(false) {
                println!("Deleted message {message_id}");
            } else {
                println!("Message '{message_id}' not found");
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}

/// Spawn a background task that polls for new messages.
/// Returns a handle that can be used to stop it.
pub fn spawn_watcher(
    session: Session,
    channel_id: String,
    stop: Arc<AtomicBool>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut seen: HashSet<String> = HashSet::new();

        let q = format!(
            "query {{ messages(channelId: \"{channel_id}\") {{ id }} }}"
        );
        if let Ok(data) = session.query(&q).await {
            for msg in array(&data, "messages") {
                if let Some(id) = msg["id"].as_str() {
                    seen.insert(id.to_string());
                }
            }
        }

        println!("Watching channel {channel_id}... (use 'unwatch' to stop)");

        while !stop.load(Ordering::Relaxed) {
            sleep(Duration::from_secs(2)).await;
            if stop.load(Ordering::Relaxed) {
                break;
            }

            let q = format!(
                "query {{ messages(channelId: \"{channel_id}\") {{ id authorId content timestamp }} }}"
            );
            if let Ok(data) = session.query(&q).await {
                for msg in array(&data, "messages") {
                    let id = match msg["id"].as_str() {
                        Some(id) => id.to_string(),
                        None => continue,
                    };
                    if seen.insert(id) {
                        let ts = msg["timestamp"].as_i64().unwrap_or(0);
                        println!(
                            "[{}] <{}> {}",
                            fmt_timestamp(ts),
                            get_str(msg, "authorId"),
                            get_str(msg, "content")
                        );
                    }
                }
            }
        }
    })
}

pub fn print_help() {
    let commands = [
        ("register <username>", "Create a user and set as current"),
        ("me",                  "Show current user info"),
        ("users",               "List all users"),
        ("guilds",              "List all guilds"),
        ("guild <id>",          "Show guild details and channels"),
        ("channels <guild_id>", "List channels in a guild"),
        ("messages <chan_id>",  "Show messages in a channel"),
        ("create-guild <name>", "Create a new guild"),
        ("create-channel <guild_id> <name>", "Create a channel in a guild"),
        ("send <chan_id> <msg>","Send a message"),
        ("watch <chan_id>",     "Poll for new messages in background"),
        ("unwatch",             "Stop watching the current channel"),
        ("delete <msg_id>",     "Delete a message"),
        ("help",                "Show this help"),
        ("quit",                "Exit"),
    ];

    let usage_width = commands.iter().map(|(u, _)| u.len()).max().unwrap_or(24);
    println!("Commands:");
    for (usage, desc) in &commands {
        println!("  {:width$}  {}", usage, desc, width = usage_width + 2);
    }
}

pub fn split_once(input: &str) -> Option<(&str, &str)> {
    let trimmed = input.trim();
    let idx = trimmed.find(char::is_whitespace)?;
    let (cmd, rest) = trimmed.split_at(idx);
    Some((cmd, rest.trim()))
}

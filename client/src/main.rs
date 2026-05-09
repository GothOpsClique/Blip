<<<<<<< HEAD
mod commands;
mod session;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::io::{self, BufRead, Write};

use commands::{
    cmd_channels, cmd_create_channel, cmd_create_guild, cmd_delete, cmd_guild, cmd_guilds,
    cmd_me, cmd_messages, cmd_register, cmd_send, cmd_users, print_help, spawn_watcher, split_once,
};
use session::Session;
=======
use log::{error, info};
use protocol::Message;
use std::env;
use tokio::io::{self, AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
>>>>>>> 3cf69b3 (feat(server/channels): add joinable channels WIP)

#[tokio::main]
async fn main() {
    let server_url = resolve_server_url();
    println!("Blip GraphQL Client");
    println!("Server: {}/graphql", server_url.trim_end_matches('/'));
    println!("Type 'help' for commands\n");

    let session = Session::new(&server_url);
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();

    let watch_stop = Arc::new(AtomicBool::new(false));
    let mut watch_task: Option<tokio::task::JoinHandle<()>> = None;

    loop {
        print!("> ");
        let _ = io::stdout().flush();
        line.clear();

        if reader.read_line(&mut line).is_err() {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

<<<<<<< HEAD
        let (cmd, rest) = split_once(line).unwrap_or((line, ""));

        match cmd {
            "quit" | "exit" | "q" => {
                watch_stop.store(true, Ordering::Relaxed);
                if let Some(task) = watch_task.take() {
                    task.abort();
                }
                println!("Goodbye!");
                break;
            }
            "help" | "h" | "?" => print_help(),
            "register" => {
                if rest.is_empty() { println!("Usage: register <username>"); }
                else { cmd_register(&session, rest).await; }
            }
            "me" => cmd_me(&session).await,
            "users" => cmd_users(&session).await,
            "guilds" => cmd_guilds(&session).await,
            "guild" => {
                if rest.is_empty() { println!("Usage: guild <id>"); }
                else { cmd_guild(&session, rest).await; }
            }
            "channels" => {
                if rest.is_empty() { println!("Usage: channels <guild_id>"); }
                else { cmd_channels(&session, rest).await; }
            }
            "create-guild" => {
                if rest.is_empty() { println!("Usage: create-guild <name>"); }
                else { cmd_create_guild(&session, rest).await; }
            }
            "create-channel" => {
                let (gid, name) = split_once(rest).unwrap_or((rest, ""));
                if name.is_empty() { println!("Usage: create-channel <guild_id> <name>"); }
                else { cmd_create_channel(&session, gid, name).await; }
            }
            "messages" => {
                if rest.is_empty() { println!("Usage: messages <channel_id>"); }
                else { cmd_messages(&session, rest).await; }
            }
            "send" => {
                let (chan, msg) = split_once(rest).unwrap_or((rest, ""));
                if msg.is_empty() { println!("Usage: send <channel_id> <message>"); }
                else { cmd_send(&session, chan, msg).await; }
            }
            "watch" => {
                if rest.is_empty() {
                    println!("Usage: watch <channel_id>");
                } else {
                    watch_stop.store(true, Ordering::Relaxed);
                    if let Some(task) = watch_task.take() {
                        task.abort();
                    }
                    watch_stop.store(false, Ordering::Relaxed);
                    let task = spawn_watcher(session.clone(), rest.to_string(), watch_stop.clone());
                    watch_task = Some(task);
                }
            }
            "unwatch" => {
                watch_stop.store(true, Ordering::Relaxed);
                if let Some(task) = watch_task.take() {
                    task.abort();
                }
                println!("Stopped watching");
            }
            "delete" => {
                if rest.is_empty() { println!("Usage: delete <message_id>"); }
                else { cmd_delete(&session, rest).await; }
            }
            _ => println!("Unknown command: '{cmd}'. Type 'help'"),
=======
        if let Err(e) = protocol::send_message(&mut writer, Message { msg: &trimmed.to_string(), channel: 1 }).await {
            eprintln!("Error sending message: {}", e);
            break;
>>>>>>> 3cf69b3 (feat(server/channels): add joinable channels WIP)
        }
    }
}

fn resolve_server_url() -> String {
    let url = std::env::args().nth(1).unwrap_or_else(|| "localhost:6666".to_string());
    if url.starts_with("http://") || url.starts_with("https://") {
        url
    } else {
        format!("http://{url}")
    }
}

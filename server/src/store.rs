use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use log::debug;
use protocol::{Channel, ChannelId, Guild, GuildId, Message, MessageId, User, UserId};

#[derive(Clone, Default)]
pub struct Store {
    users: Arc<RwLock<HashMap<String, User>>>,
    guilds: Arc<RwLock<HashMap<String, Guild>>>,
    channels: Arc<RwLock<HashMap<String, Channel>>>,
    messages: Arc<RwLock<HashMap<String, Message>>>,
}

impl Store {
    pub fn new() -> Self {
        debug!("Store initialized");
        Store {
            users: Arc::new(RwLock::new(HashMap::new())),
            guilds: Arc::new(RwLock::new(HashMap::new())),
            channels: Arc::new(RwLock::new(HashMap::new())),
            messages: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // User operations
    pub async fn get_user(&self, id: &str) -> Option<User> {
        self.users.read().await.get(id).cloned()
    }

    pub async fn list_users(&self) -> Vec<User> {
        self.users.read().await.values().cloned().collect()
    }

    pub async fn create_user(&self, username: String) -> User {
        let user = User {
            id: UserId(uuid::Uuid::new_v4().to_string()),
            username,
        };
        self.users.write().await.insert(user.id.0.clone(), user.clone());
        debug!("User created: {}", user.id);
        user
    }

    // Guild operations
    pub async fn get_guild(&self, id: &str) -> Option<Guild> {
        self.guilds.read().await.get(id).cloned()
    }

    pub async fn list_guilds(&self) -> Vec<Guild> {
        self.guilds.read().await.values().cloned().collect()
    }

    pub async fn create_guild(&self, name: String, owner_id: UserId) -> Guild {
        let guild = Guild {
            id: GuildId(uuid::Uuid::new_v4().to_string()),
            name,
            owner_id,
        };
        self.guilds.write().await.insert(guild.id.0.clone(), guild.clone());
        debug!("Guild created: {}", guild.id);
        guild
    }

    pub async fn guild_exists(&self, id: &str) -> bool {
        self.guilds.read().await.contains_key(id)
    }

    // Channel operations
    pub async fn get_channel(&self, id: &str) -> Option<Channel> {
        self.channels.read().await.get(id).cloned()
    }

    pub async fn list_channels_by_guild(&self, guild_id: &str) -> Vec<Channel> {
        self.channels
            .read()
            .await
            .values()
            .filter(|ch| ch.guild_id.0 == guild_id)
            .cloned()
            .collect()
    }

    pub async fn create_channel(&self, guild_id: GuildId, name: String) -> Channel {
        let channel = Channel {
            id: ChannelId(uuid::Uuid::new_v4().to_string()),
            guild_id,
            name,
        };
        self.channels.write().await.insert(channel.id.0.clone(), channel.clone());
        debug!("Channel created: {}", channel.id);
        channel
    }

    pub async fn channel_exists(&self, id: &str) -> bool {
        self.channels.read().await.contains_key(id)
    }

    // Message operations
    pub async fn get_message(&self, id: &str) -> Option<Message> {
        self.messages.read().await.get(id).cloned()
    }

    pub async fn list_messages_by_channel(&self, channel_id: &str) -> Vec<Message> {
        self.messages
            .read()
            .await
            .values()
            .filter(|m| m.channel_id.0 == channel_id)
            .cloned()
            .collect()
    }

    pub async fn create_message(
        &self,
        channel_id: ChannelId,
        guild_id: GuildId,
        author_id: UserId,
        content: String,
    ) -> Message {
        let id = MessageId(uuid::Uuid::new_v4().to_string());
        let message_id_str = id.0.clone();
        let channel_str = channel_id.0.clone();
        let message = Message {
            id: id.clone(),
            channel_id,
            guild_id,
            author_id,
            content,
            timestamp: chrono::Utc::now().timestamp_millis(),
        };
        self.messages.write().await.insert(message_id_str.clone(), message.clone());
        debug!("Message created: {} in channel {}", message_id_str, channel_str);
        message
    }

    pub async fn delete_message(&self, id: &str) -> bool {
        let result = self.messages.write().await.remove(id).is_some();
        if result {
            debug!("Message deleted: {}", id);
        }
        result
    }
}

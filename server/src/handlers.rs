use async_graphql::{Context, Error, Object, SimpleObject};
use protocol::{Channel, ChannelId, Guild, GuildId, Message, User, UserId};
use crate::store::Store;

#[derive(Clone, SimpleObject)]
pub struct UserType {
    pub id: String,
    pub username: String,
}

impl From<User> for UserType {
    fn from(u: User) -> Self {
        UserType {
            id: u.id.0,
            username: u.username,
        }
    }
}

#[derive(Clone)]
pub struct GuildType {
    id: String,
    name: String,
    owner_id: String,
}

impl From<Guild> for GuildType {
    fn from(g: Guild) -> Self {
        GuildType {
            id: g.id.0,
            name: g.name,
            owner_id: g.owner_id.0,
        }
    }
}

#[Object]
impl GuildType {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn name(&self) -> &str {
        &self.name
    }

    async fn owner_id(&self) -> &str {
        &self.owner_id
    }

    async fn channels(&self, ctx: &Context<'_>) -> Result<Vec<ChannelType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_channels_by_guild(&self.id)
            .await
            .into_iter()
            .map(ChannelType::from)
            .collect())
    }
}

#[derive(Clone)]
pub struct ChannelType {
    id: String,
    guild_id: String,
    name: String,
}

impl From<Channel> for ChannelType {
    fn from(c: Channel) -> Self {
        ChannelType {
            id: c.id.0,
            guild_id: c.guild_id.0,
            name: c.name,
        }
    }
}

#[Object]
impl ChannelType {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn guild_id(&self) -> &str {
        &self.guild_id
    }

    async fn name(&self) -> &str {
        &self.name
    }

    async fn guild(&self, ctx: &Context<'_>) -> Result<Option<GuildType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_guild(&self.guild_id).await.map(GuildType::from))
    }

    async fn messages(&self, ctx: &Context<'_>) -> Result<Vec<MessageType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_messages_by_channel(&self.id)
            .await
            .into_iter()
            .map(MessageType::from)
            .collect())
    }
}

#[derive(Clone)]
pub struct MessageType {
    id: String,
    channel_id: String,
    guild_id: String,
    author_id: String,
    content: String,
    timestamp: i64,
}

impl From<Message> for MessageType {
    fn from(m: Message) -> Self {
        MessageType {
            id: m.id.0,
            channel_id: m.channel_id.0,
            guild_id: m.guild_id.0,
            author_id: m.author_id.0,
            content: m.content,
            timestamp: m.timestamp,
        }
    }
}

#[Object]
impl MessageType {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn channel_id(&self) -> &str {
        &self.channel_id
    }

    async fn guild_id(&self) -> &str {
        &self.guild_id
    }

    async fn author_id(&self) -> &str {
        &self.author_id
    }

    async fn content(&self) -> &str {
        &self.content
    }

    async fn timestamp(&self) -> i64 {
        self.timestamp
    }

    async fn author(&self, ctx: &Context<'_>) -> Result<Option<UserType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_user(&self.author_id).await.map(UserType::from))
    }
}

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn users(&self, ctx: &Context<'_>) -> Result<Vec<UserType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_users()
            .await
            .into_iter()
            .map(UserType::from)
            .collect())
    }

    async fn guilds(&self, ctx: &Context<'_>) -> Result<Vec<GuildType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_guilds()
            .await
            .into_iter()
            .map(GuildType::from)
            .collect())
    }

    async fn guild(&self, ctx: &Context<'_>, id: String) -> Result<Option<GuildType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_guild(&id).await.map(GuildType::from))
    }

    async fn channel(&self, ctx: &Context<'_>, id: String) -> Result<Option<ChannelType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_channel(&id).await.map(ChannelType::from))
    }

    async fn channels(&self, ctx: &Context<'_>, guild_id: String) -> Result<Vec<ChannelType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_channels_by_guild(&guild_id)
            .await
            .into_iter()
            .map(ChannelType::from)
            .collect())
    }

    async fn messages(&self, ctx: &Context<'_>, channel_id: String) -> Result<Vec<MessageType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store
            .list_messages_by_channel(&channel_id)
            .await
            .into_iter()
            .map(MessageType::from)
            .collect())
    }

    async fn message(&self, ctx: &Context<'_>, id: String) -> Result<Option<MessageType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_message(&id).await.map(MessageType::from))
    }

    async fn user(&self, ctx: &Context<'_>, id: String) -> Result<Option<UserType>, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.get_user(&id).await.map(UserType::from))
    }
}

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn create_user(&self, ctx: &Context<'_>, username: String) -> Result<UserType, Error> {
        let store = ctx.data::<Store>()?;
        Ok(UserType::from(store.create_user(username).await))
    }

    async fn create_guild(&self, ctx: &Context<'_>, name: String, owner_id: String) -> Result<GuildType, Error> {
        let store = ctx.data::<Store>()?;
        if store.get_user(&owner_id).await.is_none() {
            return Err(Error::new(format!("User '{owner_id}' not found")));
        }
        Ok(GuildType::from(store.create_guild(name, UserId(owner_id)).await))
    }

    async fn create_channel(&self, ctx: &Context<'_>, guild_id: String, name: String) -> Result<ChannelType, Error> {
        let store = ctx.data::<Store>()?;
        if !store.guild_exists(&guild_id).await {
            return Err(Error::new(format!("Guild '{}' not found", guild_id)));
        }
        Ok(ChannelType::from(
            store.create_channel(GuildId(guild_id), name).await,
        ))
    }

    async fn send_message(
        &self,
        ctx: &Context<'_>,
        channel_id: String,
        author_id: String,
        guild_id: String,
        content: String,
    ) -> Result<MessageType, Error> {
        let store = ctx.data::<Store>()?;
        if !store.guild_exists(&guild_id).await {
            return Err(Error::new(format!("Guild '{}' not found", guild_id)));
        }
        if !store.channel_exists(&channel_id).await {
            return Err(Error::new(format!("Channel '{}' not found", channel_id)));
        }
        if store.get_user(&author_id).await.is_none() {
            return Err(Error::new(format!("User '{}' not found", author_id)));
        }
        Ok(MessageType::from(
            store
                .create_message(
                    ChannelId(channel_id),
                    GuildId(guild_id),
                    UserId(author_id),
                    content,
                )
                .await,
        ))
    }

    async fn delete_message(&self, ctx: &Context<'_>, id: String) -> Result<bool, Error> {
        let store = ctx.data::<Store>()?;
        Ok(store.delete_message(&id).await)
    }
}

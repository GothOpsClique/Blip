use std::sync::Arc;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::RwLock;

#[derive(Deserialize)]
struct GraphQLResponse {
    data: Option<Value>,
    errors: Option<Vec<GraphQLError>>,
}

#[derive(Deserialize)]
struct GraphQLError {
    message: String,
}

#[derive(Clone)]
pub struct Session {
    server_url: String,
    http: reqwest::Client,
    current_user_id: Arc<RwLock<Option<String>>>,
}

impl Session {
    pub fn new(server_url: &str) -> Self {
        Session {
            server_url: format!("{}/graphql", server_url.trim_end_matches('/')),
            http: reqwest::Client::new(),
            current_user_id: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn query(&self, query: &str) -> Result<Value, String> {
        let body = serde_json::json!({ "query": query });
        let resp = self
            .http
            .post(&self.server_url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {e}"))?;

        let gql: GraphQLResponse = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {e}"))?;

        if let Some(errors) = gql.errors {
            let msgs: Vec<String> = errors.into_iter().map(|e| e.message).collect();
            return Err(msgs.join("\n"));
        }

        gql.data.ok_or_else(|| "Empty response".to_string())
    }

    pub async fn set_user_id(&self, id: String) {
        *self.current_user_id.write().await = Some(id);
    }

    pub async fn user_id(&self) -> Result<String, &'static str> {
        self.current_user_id
            .read()
            .await
            .clone()
            .ok_or("Not logged in. Use 'register <username>' first")
    }
}

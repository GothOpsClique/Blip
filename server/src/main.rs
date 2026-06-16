mod config;
mod handlers;
mod store;

use async_graphql::http::{playground_source, GraphQLPlaygroundConfig};
use async_graphql::{EmptySubscription, Schema};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    extract::State,
    response::{Html, IntoResponse},
    Router,
};
use log::{error, info};


use handlers::{MutationRoot, QueryRoot};
use store::Store;

type BlipSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

async fn graphql_handler(
    State(schema): State<BlipSchema>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

async fn graphql_playground() -> impl IntoResponse {
    Html(playground_source(
        GraphQLPlaygroundConfig::new("/graphql").title("Blip GraphQL"),
    ))
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let store = Store::new();
    let config = config::Config::new();

    let schema = Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(store.clone())
        .finish();

    let addr = format!("{}:{}", config.host, config.port);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| {
            error!("Failed to bind to {}: {}", addr, e);
            std::process::exit(1);
        });

    info!("GraphQL server listening on http://{}", addr);

    let app = Router::new()
        .route("/graphql", axum::routing::post(graphql_handler).get(graphql_playground))
        .with_state(schema);

    if let Err(e) = axum::serve(listener, app).await {
        error!("Server error: {}", e);
    }
}

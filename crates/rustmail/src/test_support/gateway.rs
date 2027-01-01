use serenity::all::{
    Cache, Context, GatewayIntents, Http, Shard, ShardId, ShardInfo, ShardManager,
    ShardManagerOptions, ShardMessenger, ShardRunner, ShardRunnerOptions,
};
use std::sync::{Arc, OnceLock};
use tokio::sync::{Mutex, RwLock};

async fn serve_gateway_handshake() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test gateway");
    let address = listener.local_addr().expect("test gateway address");
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accept the shard");
        tokio_tungstenite::accept_async(stream).await
    });
    format!("ws://{address}")
}

pub async fn event_context(http: Arc<Http>) -> Context {
    let data = Arc::new(RwLock::default());
    let cache = Arc::new(Cache::new());
    let ws_url = Arc::new(Mutex::new(serve_gateway_handshake().await));
    let shard_id = ShardId(0);
    let intents = GatewayIntents::empty();

    let shard = Shard::new(
        ws_url.clone(),
        "token",
        ShardInfo {
            id: shard_id,
            total: 1,
        },
        intents,
        None,
    )
    .await
    .expect("connect to the test gateway");
    let (manager, _) = ShardManager::new(ShardManagerOptions {
        data: data.clone(),
        event_handlers: Vec::new(),
        raw_event_handlers: Vec::new(),
        framework: Arc::new(OnceLock::new()),
        shard_index: 0,
        shard_init: 0,
        shard_total: 1,
        ws_url,
        cache: cache.clone(),
        http: http.clone(),
        intents,
        presence: None,
    });
    let runner = ShardRunner::new(ShardRunnerOptions {
        data: data.clone(),
        event_handlers: Vec::new(),
        raw_event_handlers: Vec::new(),
        framework: None,
        manager,
        shard,
        cache: cache.clone(),
        http: http.clone(),
    });

    Context {
        data,
        shard: ShardMessenger::new(&runner),
        shard_id,
        http,
        cache,
    }
}

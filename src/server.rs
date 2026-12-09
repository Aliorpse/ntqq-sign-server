use std::net::SocketAddr;
use std::time::Instant;

use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};

use crate::config::ServerConfig;
use crate::signer::Signer;
use crate::version::{APP_INFO, AppInfo};

#[derive(Deserialize)]
struct SecSignRequest {
    #[serde(default)]
    uin: i64,
    command: String,
    seq: i32,
    body: String,
}

#[derive(Serialize)]
struct SignerResponse {
    code: i32,
    message: Option<String>,
    value: Option<SecSignResult>,
}

#[derive(Serialize)]
struct SecSignResult {
    sec_sign: String,
    sec_token: String,
    sec_extra: String,
}

pub async fn serve(cfg: ServerConfig, signer: Signer) -> std::io::Result<()> {
    let prefix = cfg.root.trim_end_matches('/');
    let app = Router::new()
        .route(&format!("{prefix}/appinfo"), get(get_app_info))
        .route(&format!("{prefix}/sign/sec-sign"), post(sec_sign))
        .with_state(signer);

    let listener = TcpListener::bind(cfg.addr).await?;
    tracing::info!(addr = %cfg.addr, root = %cfg.root, "HTTP server listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
}

async fn shutdown_signal() {
    let mut sigterm = signal(SignalKind::terminate()).expect("failed to install SIGTERM handler");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        _ = sigterm.recv() => {},
    }
    tracing::info!("shutting down");
}

async fn get_app_info(ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Json<&'static AppInfo> {
    tracing::info!(%peer, "appinfo");
    Json(&APP_INFO)
}

async fn sec_sign(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    State(signer): State<Signer>,
    Json(req): Json<SecSignRequest>,
) -> (StatusCode, Json<SignerResponse>) {
    let started = Instant::now();
    let body = match hex::decode(&req.body) {
        Ok(bytes) => bytes,
        Err(e) => {
            tracing::warn!(%peer, uin = req.uin, cmd = %req.command, seq = req.seq, error = %e, "invalid body hex");
            return (
                StatusCode::BAD_REQUEST,
                Json(SignerResponse {
                    code: 400,
                    message: Some(format!("invalid body hex: {e}")),
                    value: None,
                }),
            );
        }
    };

    match signer.sign(&req.command, body, req.seq).await {
        Ok(out) => {
            tracing::info!(
                %peer,
                uin = req.uin,
                cmd = %req.command,
                seq = req.seq,
                elapsed_ms = started.elapsed().as_millis(),
                "signed"
            );
            (
                StatusCode::OK,
                Json(SignerResponse {
                    code: 0,
                    message: None,
                    value: Some(SecSignResult {
                        sec_sign: hex::encode(&out.sign),
                        sec_token: hex::encode(&out.token),
                        sec_extra: hex::encode(&out.extra),
                    }),
                }),
            )
        }
        Err(e) => {
            tracing::error!(
                %peer,
                uin = req.uin,
                cmd = %req.command,
                seq = req.seq,
                error = %e,
                "sign failed"
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(SignerResponse {
                    code: -1,
                    message: Some(e),
                    value: None,
                }),
            )
        }
    }
}

//! A small website served from the test process.

// Each test file compiles its own copy and uses a part of it.
#![allow(dead_code)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub enum Reply {
    Body(&'static str, String),
    Redirect(u16, &'static str),
    /// Status and headers as they are written, and the body.
    Raw(String, String),
}

pub struct Site {
    pub addr: SocketAddr,
    /// Paths requested, in order.
    hits: Arc<Mutex<Vec<String>>>,
    /// The Authorization header of each request, in the same order.
    auth: Arc<Mutex<Vec<Option<String>>>>,
}

impl Site {
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    pub fn hits(&self, path: &str) -> usize {
        self.hits
            .lock()
            .unwrap()
            .iter()
            .filter(|p| *p == path)
            .count()
    }

    /// What was sent as Authorization, request by request.
    pub fn authorizations(&self) -> Vec<Option<String>> {
        self.auth.lock().unwrap().clone()
    }
}

/// Serve `routes` (built from the listening address) on a free local port.
/// Unknown paths answer 404.
pub async fn serve(routes: impl FnOnce(SocketAddr) -> HashMap<&'static str, Reply>) -> Site {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let routes = Arc::new(routes(addr));
    let hits = Arc::new(Mutex::new(Vec::new()));
    let auth = Arc::new(Mutex::new(Vec::new()));

    let log = hits.clone();
    let auth_log = auth.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let routes = routes.clone();
            let log = log.clone();
            let auth_log = auth_log.clone();
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut chunk = [0u8; 2048];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
                        _ => return,
                    }
                }
                let request = String::from_utf8_lossy(&request);
                let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
                log.lock().unwrap().push(path.clone());
                auth_log
                    .lock()
                    .unwrap()
                    .push(request.lines().find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("authorization")
                            .then(|| value.trim().to_string())
                    }));

                let response = match routes.get(path.as_str()) {
                    Some(Reply::Body(content_type, body)) => format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    Some(Reply::Redirect(status, location)) => format!(
                        "HTTP/1.1 {status} Moved\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    ),
                    Some(Reply::Raw(head, body)) => format!(
                        "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    None => "HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found".to_string(),
                };
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });

    Site { addr, hits, auth }
}

/// A page with nothing to complain about, plus `extra_head` and `body`.
pub fn html(title: &str, extra_head: &str, body: &str) -> Reply {
    Reply::Body(
        "text/html; charset=utf-8",
        format!(
            r#"<!doctype html><html lang="en"><head>
<title>{title}</title>
<meta name="description" content="A description written for the page called {title}, long enough to pass the checks.">
<meta name="viewport" content="width=device-width, initial-scale=1">
{extra_head}
</head><body><h1>{title}</h1>{body}</body></html>"#
        ),
    )
}

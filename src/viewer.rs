use crate::{Config, Error, Result, activation::Mode, http::Forum};
use std::{
    fs,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};
use tiny_http::{Method, Request, Response, Server};

fn header<'a>(req: &'a Request, name: &'static str) -> Option<&'a str> {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}
fn serve(
    req: &mut Request,
    config: &Config,
    session: &mut crate::discovery::SessionIndex,
    host: &str,
    token: &str,
) -> Result<(&'static str, Vec<u8>)> {
    if header(req, "Host") != Some(host)
        || header(req, "Origin").is_some_and(|v| v != format!("http://{host}"))
    {
        return Err(Error::Denied);
    }
    let path = req.url().split('?').next().unwrap_or("").to_owned();
    if req.method() == &Method::Get {
        let file = if path == "/" {
            "index.html"
        } else {
            path.strip_prefix("/_app/").ok_or(Error::Denied)?;
            &path[1..]
        };
        if !file
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./".contains(c))
            || file.contains("..")
        {
            return Err(Error::Denied);
        }
        let mime = match file.rsplit('.').next() {
            Some("js") => "text/javascript",
            Some("html") => "text/html",
            Some("css") => "text/css",
            Some("woff2") => "font/woff2",
            Some("json") => "application/json",
            _ => return Err(Error::Denied),
        };
        return Ok((
            mime,
            fs::read(Path::new("web/build").join(file)).map_err(|_| Error::Invalid)?,
        ));
    }
    if req.method() != &Method::Post
        || header(req, "Origin").is_none()
        || header(req, "X-Cortex") != Some(token)
    {
        return Err(Error::Denied);
    }
    let mut query = String::new();
    match path.as_str() {
        "/graph" => (),
        "/recall" | "/search" => {
            req.as_reader()
                .take(4097)
                .read_to_string(&mut query)
                .map_err(|_| Error::Invalid)?;
            if query.len() > 4096 || query.trim().is_empty() {
                return Err(Error::Invalid);
            }
        }
        _ => return Err(Error::Invalid),
    }
    let result = if config.discover {
        let index = session.connect(config)?;
        let search = Some((query.as_str(), Mode::Graph, 10, true));
        match path.as_str() {
            "/graph" => index.read(None)?,
            "/recall" => index.read(search)?,
            _ => serde_json::json!({"graph":index.read(None)?,"result":index.read(search)?}),
        }
    } else {
        let mut forum = Forum::connect(config.clone())?;
        match path.as_str() {
            "/graph" => forum.graph()?,
            "/recall" => forum.recall_mode(&query, 10, true, Mode::Graph)?,
            _ => {
                let graph = forum.graph()?;
                let result =
                    Forum::connect(config.clone())?.recall_mode(&query, 10, true, Mode::Graph)?;
                serde_json::json!({"graph":graph,"result":result})
            }
        }
    };
    Ok(("application/json", result.to_string().into_bytes()))
}
pub fn run(mut config: Config) -> Result<()> {
    config.write = false;
    let host = "127.0.0.1:4596";
    let server = Server::http(host).map_err(|_| Error::Config)?;
    let token = uuid::Uuid::new_v4().to_string();
    println!("http://{host}/#{token}");
    let deadline = Instant::now() + Duration::from_secs(1800);
    let mut session = crate::discovery::SessionIndex::default();
    // One synchronous worker bounds per-viewer forum scans.
    while let Some(mut req) = server
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| Error::Incomplete)?
    {
        if Instant::now() >= deadline {
            break;
        }
        let (code, mime, body) = match serve(&mut req, &config, &mut session, host, &token) {
            Ok((mime, body)) => (200, mime, body),
            Err(Error::Denied) => (403, "text/plain", b"Access denied".to_vec()),
            Err(e) => (400, "text/plain", e.to_string().into_bytes()),
        };
        let mut response = Response::from_data(body).with_status_code(code);
        for (key, value) in [
            ("Content-Type", mime),
            ("Cache-Control", "no-store"),
            ("Referrer-Policy", "no-referrer"),
            ("X-Frame-Options", "DENY"),
            ("X-Content-Type-Options", "nosniff"),
        ] {
            response
                .add_header(tiny_http::Header::from_bytes(key, value).map_err(|_| Error::Config)?)
        }
        if let Err(e) = req.respond(response) {
            eprintln!("Viewer disconnected ({})", e.kind())
        }
    }
    Ok(())
}

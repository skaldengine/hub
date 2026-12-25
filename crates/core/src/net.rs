use crate::{
    VERSION,
    fail::{Fail, Result},
};
use std::{sync::Arc, time::Duration};
use ureq::{
    Agent, Body, Error,
    http::Response,
    tls::{RootCerts, TlsConfig},
};

const MOST_TEXT: u64 = 8 << 20;

pub struct Http {
    agent: Agent,
    server: Option<String>,
}

pub struct Page {
    pub status: u16,
    pub etag: Option<String>,
    pub text: String,
}

impl Http {
    #[expect(deprecated, reason = "ring builds without other tools")]
    pub fn new(server: Option<String>) -> Self {
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .https_only(server.is_none())
            .http_status_as_error(false)
            .user_agent(format!("skald-hub/{VERSION}"))
            .timeout_resolve(Some(Duration::from_secs(10)))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .build();
        Self { agent: config.new_agent(), server }
    }
    pub fn trusts(&self, url: &str) -> bool {
        url.starts_with("https://") || self.server.as_ref().is_some_and(|s| url.starts_with(&format!("{s}/")))
    }
    pub fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Response<Body>> {
        if !self.trusts(url) {
            return Err(Fail::new("bad_address").with("url", url));
        }
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request.call().map_err(|e| of_net(&e))
    }
    pub fn text(&self, url: &str, etag: Option<&str>) -> Result<Page> {
        let mut headers = vec![];
        if url.contains("/repos/") {
            headers.push(("Accept", "application/vnd.github+json"));
        }
        if let Some(tag) = etag {
            headers.push(("If-None-Match", tag));
        }
        let mut answer = self.get(url, &headers)?;
        let status = answer.status().as_u16();
        let header = |name: &str| answer.headers().get(name).and_then(|v| v.to_str().ok()).map(String::from);
        if matches!(status, 403 | 429) && header("x-ratelimit-remaining").as_deref() == Some("0") {
            return Err(Fail::new("too_many"));
        }
        if status != 404 && status != 304 {
            good(status)?;
        }
        let etag = header("etag");
        let text = answer.body_mut().with_config().limit(MOST_TEXT).read_to_string().map_err(|e| of_net(&e))?;
        Ok(Page { status, etag, text })
    }
}

pub fn good(status: u16) -> Result<()> {
    match status {
        200..=299 => Ok(()),
        408 | 429 | 500..=599 => Err(Fail::new("server_down").with("status", status)),
        _ => Err(Fail::new("server_says").with("status", status)),
    }
}

pub fn of_net(e: &Error) -> Fail {
    let code = match e {
        Error::RequireHttpsOnly(_) | Error::BadUri(_) => return Fail::new("bad_address").with("url", e),
        Error::Tls(_) | Error::Rustls(_) => "no_trust",
        Error::BodyExceedsLimit(_) => "bad_answer",
        _ => "offline",
    };
    Fail::new(code).with("detail", e)
}

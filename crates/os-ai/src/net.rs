// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! HTTP(S) for the providers, as tools/updater does it: rustls with ring, checked against the system's certificate
//! store. Status codes do not turn into errors, so a provider can read the error message in the body.

use std::time::Duration;

use ureq::tls::{Certificate, RootCerts, TlsConfig, TlsProvider};

/// An agent that waits up to `wait` for an answer (a model can think for minutes).
pub(crate) fn agent(wait: Duration) -> Result<ureq::Agent, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let found = rustls_native_certs::load_native_certs();
    let certs: Vec<Certificate<'static>> = found.certs.iter().map(|c| Certificate::from_der(c.as_ref()).to_owned()).collect();
    if certs.is_empty() {
        let why = found.errors.first().map(|e| format!(" : {e}")).unwrap_or_default();
        return Err(format!("aucun certificat dans le magasin du système{why}"));
    }
    let tls = TlsConfig::builder().provider(TlsProvider::Rustls).root_certs(RootCerts::new_with_certs(&certs)).build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .user_agent(format!("glstudio/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(wait))
        .timeout_per_read(Some(wait))
        .build();
    Ok(config.into())
}

/// POSTs `body` as JSON with `headers`; the status and the body (up to 8 MiB).
pub(crate) fn post_json(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)], body: &serde_json::Value) -> Result<(u16, Vec<u8>), String> {
    let bytes = serde_json::to_vec(body).map_err(|e| e.to_string())?;
    let mut req = agent.post(url).header("content-type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut r = req.send(&bytes[..]).map_err(|e| format!("{url} : {e}"))?;
    let status = r.status().as_u16();
    let body = r.body_mut().with_config().limit(8 << 20).read_to_vec().map_err(|e| format!("{url} : {e}"))?;
    Ok((status, body))
}

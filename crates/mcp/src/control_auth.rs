//! Authentication of the control channel (#777).
//!
//! Anything on the machine, and a web page that POSTs `text/plain` to `127.0.0.1:<port>`, can
//! reach a loopback port. So the first line of every connection must be
//! `{"id":…,"method":"auth","params":{"token":"…"}}`, with the secret the app made at start. The
//! app keeps it in memory and writes it to a file only the user can read (or the user chooses it
//! with `GRIDCRAFT_CONTROL_TOKEN`); [`Remote`](crate::Remote) reads it from the same places.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
use sha2::Digest as _;

/// Environment variable holding a token chosen by the user. The app uses it instead of making
/// one (and writes no file); clients use it instead of reading the file.
pub const TOKEN_ENV: &str = "GRIDCRAFT_CONTROL_TOKEN";
/// The method of the handshake line.
pub const AUTH_METHOD: &str = "auth";
/// The method of the server's challenge line: the server speaks first and proves it holds the
/// token before the token itself goes on the wire (#4573).
pub const CHALLENGE_METHOD: &str = "authChallenge";
/// Shortest token the app accepts from the user (a made one has 256 bits).
pub const MIN_TOKEN_LEN: usize = 16;
/// Longest first line the app reads from a peer that hasn't authenticated yet.
pub const MAX_AUTH_LINE: usize = 4096;

/// Compare two secrets without stopping at the first difference. Unequal lengths are unequal
/// at once (the length of a token isn't secret).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    // Keep the optimiser from turning the loop into an early exit.
    std::hint::black_box(diff) == 0
}

/// A made token as lowercase hex (two characters per byte).
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len().saturating_mul(2));
    for b in bytes {
        s.push(char::from(DIGITS[usize::from(b >> 4)]));
        s.push(char::from(DIGITS[usize::from(b & 15)]));
    }
    s
}

/// A server nonce: public by construction (it travels in the clear), mixed from the clock, the
/// process and a counter, so a proof made for one connection never passes on another.
pub fn fresh_nonce() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mix = n.rotate_left(17) ^ (std::process::id() as u64).rotate_left(31) ^ COUNTER.fetch_add(1, Ordering::Relaxed);
    hex(&sha2::Sha256::digest(mix.to_le_bytes()))
}

/// HMAC-SHA256 keyed by the token (RFC 2104): the proof both sides exchange. A listener without
/// the token can't make one, whatever it sees on the wire.
pub fn token_mac(token: &str, data: &[u8]) -> String {
    const BLOCK: usize = 64;
    let mut key = [0u8; BLOCK];
    let tk = token.as_bytes();
    if tk.len() > BLOCK {
        key[..32].copy_from_slice(&sha2::Sha256::digest(tk));
    } else {
        key[..tk.len()].copy_from_slice(tk);
    }
    let mut inner = sha2::Sha256::new();
    inner.update(key.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>());
    inner.update(data);
    let mut outer = sha2::Sha256::new();
    outer.update(key.iter().map(|b| b ^ 0x5c).collect::<Vec<u8>>());
    outer.update(inner.finalize());
    hex(&outer.finalize())
}

/// The server's first line: a nonce the client answers with a MAC of.
pub fn challenge_line(nonce: &str) -> String {
    json!({"method": CHALLENGE_METHOD, "params": {"nonce": nonce}}).to_string()
}

/// The client's answer to a challenge: its MAC, with the nonce it got — the token itself stays
/// off the wire.
pub fn proof_line(id: u64, token: &str, nonce: &str) -> String {
    json!({"id": id, "method": AUTH_METHOD, "params": {"proof": token_mac(token, nonce.as_bytes()), "nonce": nonce}}).to_string()
}

/// The authenticated reply, carrying the server's own MAC over the same nonce, so a squatter
/// without the token can't make a client trust a forged `ok`.
pub fn authenticated_reply(id: u64, token: &str, nonce: &str) -> Value {
    json!({"id": id, "ok": true, "result": {"authenticated": true, "proof": token_mac(token, format!("{nonce}server").as_bytes())}})
}

/// Check a connection's first line against the nonce the server sent for it. `Ok` is the reply to
/// send before serving further requests; `Err` is the reply for a refused connection, which the
/// caller sends and then closes. The refusal is the same whatever was wrong, so it tells a
/// stranger nothing.
pub fn check_proof_line(line: &str, token: &str, nonce: &str) -> Result<Value, Value> {
    let refused = || json!({"ok": false, "error": "authentication required"});
    let msg: Value = serde_json::from_str(line.trim()).map_err(|_| refused())?;
    if msg.get("method").and_then(Value::as_str) != Some(AUTH_METHOD) {
        return Err(refused());
    }
    let proof = msg.get("params").and_then(|p| p.get("proof")).and_then(Value::as_str).unwrap_or("");
    let given = msg.get("params").and_then(|p| p.get("nonce")).and_then(Value::as_str).unwrap_or("");
    // The nonce must be the one this connection got, and the proof must be its MAC.
    let id = msg.get("id").cloned().unwrap_or(Value::Null);
    if !nonce.is_empty()
        && constant_time_eq(given.as_bytes(), nonce.as_bytes())
        && constant_time_eq(proof.as_bytes(), token_mac(token, nonce.as_bytes()).as_bytes())
    {
        Ok(authenticated_reply(serde_json::from_value::<u64>(id).unwrap_or(0), token, nonce))
    } else {
        Err(refused())
    }
}

/// The handshake line a client sends first.
pub fn auth_line(id: u64, token: &str) -> String {
    json!({"id": id, "method": AUTH_METHOD, "params": {"token": token}}).to_string()
}

/// Check a connection's first line. `Ok` is the reply to send before serving further requests;
/// `Err` is the reply for a refused connection, which the caller sends and then closes. The
/// refusal is the same whatever was wrong, so it tells a stranger nothing.
pub fn check_first_line(line: &str, token: &str) -> Result<Value, Value> {
    let refused = || json!({"ok": false, "error": "authentication required"});
    let msg: Value = serde_json::from_str(line.trim()).map_err(|_| refused())?;
    if msg.get("method").and_then(Value::as_str) != Some(AUTH_METHOD) {
        return Err(refused());
    }
    let given = msg.get("params").and_then(|p| p.get("token")).and_then(Value::as_str).unwrap_or("");
    // Always compare, so a missing token costs the same as a wrong one.
    if constant_time_eq(given.as_bytes(), token.as_bytes()) && !token.is_empty() {
        Ok(json!({"id": msg.get("id").cloned().unwrap_or(Value::Null), "ok": true, "result": {"authenticated": true}}))
    } else {
        Err(refused())
    }
}

/// An app-selected folder for the tokens, set once before any window exists. The nightly channel
/// points it at its own private profile, so a nightly control server can never write the stable
/// app's token (and two channels can never authenticate each other).
static TOKEN_ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Choose the token folder for this process. Only a desktop app that owns its data root calls
/// this; a client (`gridcraft-cli`, the MCP bridge) keeps reading the app's own folder.
pub fn set_token_root(dir: PathBuf) -> Result<(), String> {
    if !dir.is_absolute() {
        return Err("the control token folder must be absolute".into());
    }
    TOKEN_ROOT.set(dir).map_err(|_| "the control token folder was already selected".to_string())
}

/// The folder tokens go in: [`set_token_root`]'s when an app chose one, else the user's own.
pub fn token_root() -> Option<PathBuf> {
    TOKEN_ROOT.get().cloned().or_else(default_token_root)
}

fn default_token_root() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        PathBuf::from(std::env::var_os("USERPROFILE").filter(|v| !v.is_empty())?).join(".gridcraft")
    } else if let Some(run) = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        PathBuf::from(run).join("gridcraft")
    } else {
        PathBuf::from(std::env::var_os("HOME").filter(|v| !v.is_empty())?).join(".cache").join("gridcraft")
    };
    Some(dir)
}

/// Where the app writes the token it made for `port`, and where clients look for it: a folder
/// only the user can open (`$XDG_RUNTIME_DIR/gridcraft`, else `~/.cache/gridcraft`; on Windows
/// `%USERPROFILE%\.gridcraft`), file `control-<port>.token`. `None` when no such folder is known.
pub fn token_path(port: u16) -> Option<PathBuf> {
    Some(token_root()?.join(format!("control-{port}.token")))
}

/// The port of a control address (`127.0.0.1:7979` → 7979).
fn port_of(addr: &str) -> Option<u16> {
    addr.rsplit(':').next()?.parse().ok()
}

/// The token a client uses for `addr`: [`TOKEN_ENV`] if set, else the file the app wrote.
pub fn client_token(addr: &str) -> Result<String, String> {
    if let Ok(t) = std::env::var(TOKEN_ENV)
        && !t.trim().is_empty()
    {
        return Ok(t.trim().to_string());
    }
    let path = port_of(addr).and_then(token_path).ok_or_else(|| format!("no control token: set {TOKEN_ENV}"))?;
    match std::fs::read_to_string(&path) {
        Ok(t) if !t.trim().is_empty() => Ok(t.trim().to_string()),
        _ => Err(format!("no control token: set {TOKEN_ENV}, or start the app on this machine and user (it writes {})", path.display())),
    }
}

/// Write `token` to [`token_path`] for the app: the folder is made private (mode 0700 on Unix),
/// an older file is replaced, and the new one is created readable by the user only (mode 0600).
/// Returns the path.
pub fn write_token_file(port: u16, token: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    let path = token_path(port).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no user folder for the control token"))?;
    let dir = path.parent().ok_or_else(|| std::io::Error::other("token path has no folder"))?;
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Only our own folder: leave a shared one (`$XDG_RUNTIME_DIR` itself) as it is.
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    // Replace rather than open: a leftover file may have looser permissions, or be a link.
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&path)?;
    f.write_all(token.as_bytes())?;
    f.write_all(b"\n")?;
    Ok(path)
}

//! The API on 127.0.0.1 for other programs: off unless the user's setting turns it on, listening on
//! loopback only (the address is fixed here, never taken from a setting), behind the guards.
//!
//! A change may come through the server itself (a script switching it off), so a change never waits on a
//! connection: the old server stops accepting at once and lets go of its port, and the requests it is serving, the
//! one making the change included, finish on their own.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};

use talib_core::userdb::UserDb;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, oneshot};

use crate::error::ApiError;
use crate::guard::guarded;
use crate::state::AppState;

/// The port the loopback server listens on unless the user changes it.
pub const DEFAULT_PORT: u16 = 28462;
const ENABLED_KEY: &str = "loopback.enabled";
const PORT_KEY: &str = "loopback.port";

/// The loopback server's setting, kept in user.db's settings (`loopback.enabled`, `loopback.port`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loopback {
    pub enabled: bool,
    /// 0 lets the system choose (the tests; a request cannot ask for it)
    pub port: u16,
}

impl Default for Loopback {
    fn default() -> Self {
        Loopback {
            enabled: false,
            port: DEFAULT_PORT,
        }
    }
}

impl Loopback {
    /// The setting in user.db; what is missing or unreadable there is the default.
    ///
    /// # Errors
    /// [`ApiError::User`] when user.db cannot be read.
    pub fn read(u: &UserDb) -> Result<Self, ApiError> {
        let d = Loopback::default();
        Ok(Loopback {
            enabled: u.setting(ENABLED_KEY)?.map_or(d.enabled, |v| v == "true"),
            port: u
                .setting(PORT_KEY)?
                .and_then(|v| v.parse().ok())
                .unwrap_or(d.port),
        })
    }

    /// Keeps the setting in user.db.
    ///
    /// # Errors
    /// [`ApiError::User`] when user.db cannot be written.
    pub fn save(self, u: &UserDb) -> Result<(), ApiError> {
        u.set_setting(ENABLED_KEY, if self.enabled { "true" } else { "false" })?;
        u.set_setting(PORT_KEY, &self.port.to_string())?;
        Ok(())
    }

    /// The user.db settings that are the loopback server's.
    pub const KEYS: [&str; 2] = [ENABLED_KEY, PORT_KEY];

    /// Whether a user.db setting is the loopback server's (never exported, never restored).
    #[must_use]
    pub fn is_key(key: &str) -> bool {
        Self::KEYS.contains(&key)
    }
}

struct Running {
    addr: SocketAddr,
    stop: oneshot::Sender<()>,
    /// fires when the server has dropped its listener: the port is closed
    closed: oneshot::Receiver<()>,
}

/// The loopback server: started, moved or stopped as the setting changes.
#[derive(Default)]
pub struct LoopbackServer {
    running: Mutex<Option<Running>>,
}

impl LoopbackServer {
    /// Changes the setting kept in user.db by `change` and makes the server match it, read, saved and applied under
    /// one lock: changes made at once take effect one at a time, each on top of the last. Returns the
    /// setting as changed. A `change` that fails changes nothing.
    ///
    /// The tokio Mutex is held across the reads, the bind and the save on purpose: a change
    /// read before another is saved would be lost (two changes sent together, "off" and "move", must both hold).
    /// No request waits on the server for it: the server never waits on the request making the change.
    ///
    /// # Errors
    /// [`ApiError::Conflict`] when the port cannot be listened on; user.db's errors.
    pub async fn update(
        &self,
        state: &AppState,
        change: impl FnOnce(Loopback) -> Result<Loopback, ApiError>,
    ) -> Result<Loopback, ApiError> {
        let mut running = self.running.lock().await;
        let setting = change(state.with_user(|u| Loopback::read(u)).await?)?;
        let save = async || state.with_user(move |u| setting.save(u)).await;
        switch(&mut running, state, setting, save).await?;
        Ok(setting)
    }

    /// Makes the server match `setting`, with `save` to keep it (see [`switch`]). Changes are made one at a time.
    ///
    /// # Errors
    /// [`ApiError::Conflict`] when the port cannot be listened on; what `save` returns.
    pub async fn apply(
        &self,
        state: &AppState,
        setting: Loopback,
        save: impl AsyncFnOnce() -> Result<(), ApiError>,
    ) -> Result<Option<SocketAddr>, ApiError> {
        switch(&mut *self.running.lock().await, state, setting, save).await
    }

    /// Where it listens, if it does.
    pub async fn address(&self) -> Option<SocketAddr> {
        self.running.lock().await.as_ref().map(|r| r.addr)
    }
}

/// Makes the server `running` match `setting`: stopped when off; listening on 127.0.0.1 at its port when on. Port 0
/// lets the system choose (the tests). Returns the address it listens on.
///
/// The new port is bound first: a port that cannot be bound is a conflict, and nothing changes. Then `save` keeps the
/// setting (user.db); if it fails, nothing changes either. Only then is the old server let go of and the new one
/// started.
async fn switch(
    running: &mut Option<Running>,
    state: &AppState,
    setting: Loopback,
    save: impl AsyncFnOnce() -> Result<(), ApiError>,
) -> Result<Option<SocketAddr>, ApiError> {
    let keep = setting.enabled
        && running
            .as_ref()
            .is_some_and(|r| setting.port == 0 || r.addr.port() == setting.port);
    let listener = if setting.enabled && !keep {
        Some(bind(setting.port).await?)
    } else {
        None
    };
    save().await?;
    if !keep && let Some(r) = running.take() {
        r.stop().await;
    }
    if let Some((listener, addr)) = listener {
        *running = Some(start(state, listener, addr));
    }
    Ok(running.as_ref().map(|r| r.addr))
}

async fn bind(port: u16) -> Result<(TcpListener, SocketAddr), ApiError> {
    let conflict =
        |e: io::Error| ApiError::Conflict(format!("cannot listen on 127.0.0.1:{port}: {e}"));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(conflict)?;
    let addr = listener.local_addr().map_err(conflict)?;
    Ok((listener, addr))
}

/// The server's listener, which tells when the server drops it.
struct Listening {
    inner: TcpListener,
    _closed: oneshot::Sender<()>,
}

impl axum::serve::Listener for Listening {
    type Io = TcpStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (TcpStream, SocketAddr) {
        axum::serve::Listener::accept(&mut self.inner).await
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }
}

fn start(state: &AppState, listener: TcpListener, addr: SocketAddr) -> Running {
    let app = guarded(crate::router(state.clone()), addr.port());
    let (stop, stopped) = oneshot::channel::<()>();
    let (closing, closed) = oneshot::channel::<()>();
    let listener = Listening {
        inner: listener,
        _closed: closing,
    };
    // the task ends once its last connection has; nothing waits for it
    tokio::spawn(async move {
        let serve = axum::serve(listener, app).with_graceful_shutdown(async {
            // a dropped sender stops the server too
            stopped.await.ok();
        });
        // the app logs to stderr: no tracing subscriber in a desktop app
        if let Err(e) = serve.await {
            eprintln!("loopback server: {e}");
        }
    });
    Running { addr, stop, closed }
}

impl Running {
    /// Stops accepting and waits until the port is closed, not for the connections being served.
    async fn stop(self) {
        // the receiver is gone only if the server already stopped
        self.stop.send(()).ok();
        // an error is the sender dropped with the listener: closed
        self.closed.await.ok();
    }
}

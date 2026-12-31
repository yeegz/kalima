//! A phone on the same network as a remote for the open reader: pause, go on,
//! a sentence back or on, from the top. It is told what the reader is doing
//! and how long is left, never a word of the script.
//!
//! The person turns it on for one reading and scans a code. What keeps
//! everybody else out:
//!
//! - It listens on one address of the local network, on a port the system
//!   picks, only while the `Remote` lives.
//! - The link carries a new 128-bit secret after its `#`, which browsers never
//!   send by themselves; the page sends it in a header of its own.
//! - `Host` and `Origin` have to be ours, so neither another website nor a name
//!   pointed at this computer gets anywhere.
//! - It understands five commands and reads nothing else, with a limit on
//!   every size, count and wait. One thread does all of it.
//!
//! It is plain http, as a browser trusts no certificate for a home address:
//! someone else on the network could read the secret as it passes, or put a
//! page of their own in the place of this one. From Kalima they would gain
//! what the page has: how long is left, and moving and pausing the script.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use log::{info, warn};
use qrcode::{Color, EcLevel, QrCode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specta::Type;
use std::collections::HashMap;
use std::fmt::Write;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;
use std::time::Duration;
use subtle::ConstantTimeEq;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout, Instant};

const PAGE: &str = include_str!("remote.html");
/// Modules left out on each side of the code's middle, for the mark. Odd.
const QR_HOLE: usize = 9;
const KEY: &str = "x-kalima-key";
const SEEN: &str = "x-kalima-seen";

/// A whole request; browsers send well under one kilobyte here.
const REQUEST: usize = 4096;
const HEADERS: usize = 32;
/// Open connections, and those from one address: a browser opens up to six.
const CONNECTIONS: usize = 16;
const FROM_ONE: usize = 6;
/// For a stranger's whole request to arrive, and for a known phone's next one.
const STRANGER: Duration = Duration::from_secs(5);
const KNOWN: Duration = Duration::from_secs(20);
const WRITING: Duration = Duration::from_secs(10);
/// How long a phone waits for news before it asks again, and how often there
/// is a look for some.
const NEWS: Duration = Duration::from_secs(10);
const LOOK: Duration = Duration::from_millis(150);
/// The least time between two commands.
const PACE: Duration = Duration::from_millis(60);
/// Wrong secrets before it stops for good, and the wait after each.
const WRONG: u32 = 20;
const SLOWED: Duration = Duration::from_millis(250);
const SLOWEST: Duration = Duration::from_secs(4);
/// A phone between two questions is still there.
const THERE: Duration = Duration::from_secs(4);
/// To tell the phones it is over, once the port is free.
const GOODBYE: Duration = Duration::from_millis(800);
/// A guessed time left goes in steps of this many seconds, as on the reader.
const STEP: u32 = 5;
/// The longest of our own labels, with room to spare.
const LABEL: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteCommand {
    /// Two commands rather than one that toggles: on a phone that is a moment
    /// behind, it still does what the button said.
    Pause,
    GoOn,
    Back,
    On,
    Top,
}

impl RemoteCommand {
    fn at(path: &str) -> Option<Self> {
        Some(match path {
            "/pause" => Self::Pause,
            "/go-on" => Self::GoOn,
            "/back" => Self::Back,
            "/on" => Self::On,
            "/top" => Self::Top,
            _ => return None,
        })
    }
}

/// What the reader is doing: its `Phase`, with `Paused` above the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteStatus {
    GettingReady,
    Listening,
    Steady,
    Aside,
    Paused,
    Finished,
    NoMicrophone,
    NoModel,
}

/// All a phone is ever told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteState {
    pub status: RemoteStatus,
    /// Seconds of talking left; nothing when that isn't known.
    pub left: Option<u32>,
}

impl RemoteState {
    /// As it is shown: a new number only when it says something new.
    fn rounded(self) -> Self {
        let step = match self.status {
            RemoteStatus::Steady => 1,
            _ => STEP,
        };
        Self {
            left: self.left.map(|s| s.div_ceil(step).saturating_mul(step)),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

/// Every word on the page, already translated.
#[derive(Clone, Debug, Default, Serialize, Deserialize, Type)]
pub struct RemoteLabels {
    /// The language they are in ("en", "zh-TW").
    pub language: String,
    pub direction: Direction,
    /// "Script reader"
    pub title: String,
    /// "Temporary connection": nothing of it is kept on the phone.
    pub temporary: String,
    pub pause: String,
    pub go_on: String,
    pub back: String,
    pub on: String,
    pub top: String,
    /// "Tap again to start over"
    pub again: String,
    /// "{time} left"
    pub left: String,
    pub getting_ready: String,
    pub listening: String,
    pub steady: String,
    pub aside: String,
    pub paused: String,
    pub finished: String,
    pub no_microphone: String,
    pub no_model: String,
    pub connecting: String,
    pub reconnecting: String,
    pub unreachable: String,
    pub unreachable_line: String,
    pub closed: String,
    pub closed_line: String,
    pub expired: String,
    pub expired_line: String,
}

/// An address a phone may find this computer at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
pub struct RemoteAddress {
    /// The system's name for the connection ("en0", "Wi-Fi").
    pub name: String,
    pub address: String,
}

// --- Which address ---

/// Where the phone may find this computer, the likeliest first: the
/// connection the internet comes through, then other real ones, then those of
/// virtual machines. Never a VPN's, a public one, or this computer's own.
pub fn addresses() -> Vec<RemoteAddress> {
    likeliest(connections(), way_out())
        .into_iter()
        .map(|c| RemoteAddress {
            name: c.name,
            address: c.ip.to_string(),
        })
        .collect()
}

#[derive(Clone, Debug)]
struct Connection {
    name: String,
    ip: Ipv4Addr,
    prefix: u8,
    direct: bool,
    up: bool,
}

fn connections() -> Vec<Connection> {
    let all = if_addrs::get_if_addrs().unwrap_or_else(|e| {
        warn!("Reader remote: no list of networks ({e})");
        Vec::new()
    });
    all.into_iter()
        .filter_map(|i| {
            let up = !matches!(
                i.oper_status,
                if_addrs::IfOperStatus::Down
                    | if_addrs::IfOperStatus::NotPresent
                    | if_addrs::IfOperStatus::LowerLayerDown
            );
            match i.addr {
                if_addrs::IfAddr::V4(v4) => Some(Connection {
                    ip: v4.ip,
                    prefix: v4.prefixlen,
                    direct: i.is_p2p,
                    up,
                    name: i.name,
                }),
                if_addrs::IfAddr::V6(_) => None,
            }
        })
        .collect()
}

/// The address this computer reaches the internet from. Connecting a datagram
/// socket only looks up the route: nothing is sent, and 192.0.2.1 is nobody's.
fn way_out() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

fn likeliest(all: Vec<Connection>, way_out: Option<Ipv4Addr>) -> Vec<Connection> {
    let mut found: Vec<_> = all
        .into_iter()
        .filter(|c| {
            // A tunnel is point to point, or alone in its network.
            c.ip.is_private() && c.up && !c.direct && c.prefix < 31 && !is_tunnel(&c.name)
        })
        .collect();
    found.sort_by_key(|c| {
        let made_up = is_virtual(&c.name);
        (made_up, way_out != Some(c.ip), !is_wireless(&c.name))
    });
    found.dedup_by_key(|c| c.ip);
    found
}

fn starts_with_any(name: &str, starts: &[&str]) -> bool {
    let name = name.to_lowercase();
    starts.iter().any(|s| name.starts_with(s))
}

fn contains_any(name: &str, parts: &[&str]) -> bool {
    let name = name.to_lowercase();
    parts.iter().any(|p| name.contains(p))
}

/// A VPN that doesn't say it is point to point (mostly on Windows).
fn is_tunnel(name: &str) -> bool {
    starts_with_any(
        name,
        &["utun", "tun", "tap", "ppp", "ipsec", "wg", "zt", "gpd"],
    ) || contains_any(
        name,
        &[
            "vpn",
            "wireguard",
            "tailscale",
            "zerotier",
            "nordlynx",
            "hamachi",
            "openconnect",
            "warp",
        ],
    )
}

/// Virtual machines and containers: no phone is on their network. A computer
/// sharing its own connection looks alike, so they are last, not left out.
fn is_virtual(name: &str) -> bool {
    starts_with_any(
        name,
        &[
            "bridge", "br-", "virbr", "veth", "docker", "podman", "vmnet", "vnic", "lxc", "lxd",
            "cni", "flannel",
        ],
    ) || contains_any(
        name,
        &["vethernet", "virtualbox", "vboxnet", "vmware", "hyper-v"],
    )
}

fn is_wireless(name: &str) -> bool {
    starts_with_any(name, &["wl", "wi-fi", "wifi"])
}

// --- The remote ---

/// The remote of one reading. Dropping it frees the port at once.
///
/// Don't drop it while holding a lock that `on_command` or `state` takes: it
/// waits a moment for the port to be free.
pub struct Remote {
    url: String,
    shared: Arc<Shared>,
    freed: Mutex<mpsc::Receiver<()>>,
    thread: ThreadId,
}

struct Shared {
    /// "192.168.1.20:50123", and that as an origin.
    host: String,
    origin: String,
    address: Ipv4Addr,
    secret: String,
    page: Vec<u8>,
    policy: String,
    on_command: Box<dyn Fn(RemoteCommand) + Send + Sync>,
    state: Box<dyn Fn() -> RemoteState + Send + Sync>,
    /// The state last told, and how many there were.
    told: Mutex<(u64, Option<RemoteState>)>,
    wrong: AtomicU32,
    /// Phones waiting for news, and when one last was.
    waiting: AtomicUsize,
    there: Mutex<Option<Instant>>,
    open: Mutex<HashMap<Ipv4Addr, usize>>,
    commanded: tokio::sync::Mutex<Option<Instant>>,
    stop: watch::Sender<bool>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Listens at one of `addresses()`. Both functions are called on the remote's
/// own thread, one at a time, and should return quickly.
///
/// Fails with "no_network" when the address isn't one of them (any more).
pub fn start(
    address: Ipv4Addr,
    labels: RemoteLabels,
    on_command: impl Fn(RemoteCommand) + Send + Sync + 'static,
    state: impl Fn() -> RemoteState + Send + Sync + 'static,
) -> Result<Remote, String> {
    let known = likeliest(connections(), None);
    if !known.iter().any(|c| c.ip == address) {
        return Err("no_network".into());
    }
    listen(address, &labels, Box::new(on_command), Box::new(state))
}

fn listen(
    address: Ipv4Addr,
    labels: &RemoteLabels,
    on_command: Box<dyn Fn(RemoteCommand) + Send + Sync>,
    state: Box<dyn Fn() -> RemoteState + Send + Sync>,
) -> Result<Remote, String> {
    let failed = |e: std::io::Error| {
        warn!("Reader remote did not start: {e}");
        String::from("failed")
    };
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|e| {
        warn!("Reader remote did not start: {e}");
        String::from("failed")
    })?;
    // Capitals and digits make the smaller code.
    let secret = random.iter().fold(String::new(), |mut s, byte| {
        let _ = write!(s, "{byte:02X}");
        s
    });

    let listener = std::net::TcpListener::bind(SocketAddrV4::new(address, 0)).map_err(failed)?;
    listener.set_nonblocking(true).map_err(failed)?;
    let host = listener.local_addr().map_err(failed)?.to_string();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(failed)?;
    let listener = {
        let _here = runtime.enter();
        TcpListener::from_std(listener).map_err(failed)?
    };

    let (page, policy) = page(labels);
    let origin = format!("http://{host}");
    let url = format!("{origin}/#{secret}");
    let shared = Arc::new(Shared {
        host,
        origin,
        address,
        secret,
        page,
        policy,
        on_command,
        state,
        told: Mutex::new((0, None)),
        wrong: AtomicU32::new(0),
        waiting: AtomicUsize::new(0),
        there: Mutex::new(None),
        open: Mutex::new(HashMap::new()),
        commanded: tokio::sync::Mutex::new(None),
        stop: watch::Sender::new(false),
    });
    let (free, freed) = mpsc::channel();
    let server = shared.clone();
    let thread = std::thread::Builder::new()
        .name("reader-remote".into())
        .spawn(move || {
            runtime.block_on(serve(&server, listener, &free));
            info!("Reader remote stopped");
        })
        .map_err(failed)?;
    info!("Reader remote started");
    Ok(Remote {
        url,
        shared,
        freed: Mutex::new(freed),
        thread: thread.thread().id(),
    })
}

impl Remote {
    /// The link for the phone. It holds the secret: for the screen, not a log.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The link as a QR code: an `<svg>` without a size of its own, dark on
    /// white with the margin scanners need. Empty if it can't be drawn.
    pub fn qr_svg(&self) -> String {
        qr(&self.url)
    }

    /// Whether a phone is on the page right now.
    pub fn connected(&self) -> bool {
        self.running()
            && (self.shared.waiting.load(Ordering::SeqCst) > 0
                || lock(&self.shared.there).is_some_and(|at| at.elapsed() < THERE))
    }

    /// Whether it still listens: not after too many wrong secrets.
    pub fn running(&self) -> bool {
        !*self.shared.stop.borrow()
    }

    /// Whether this computer still has the address of the link: not after it
    /// joined another network.
    pub fn reachable(&self) -> bool {
        connections()
            .iter()
            .any(|c| c.up && c.ip == self.shared.address)
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        self.shared.stop.send_replace(true);
        // From inside one of its own calls there is no waiting for itself.
        if std::thread::current().id() != self.thread {
            let _ = lock(&self.freed).recv_timeout(Duration::from_millis(300));
        }
    }
}

/// Drawn like the rest of Kalima: round where nothing is next to it, joined
/// where something is. The middle is left empty for Kalima's mark, which the
/// page draws; the error correction makes up for it.
fn qr(text: &str) -> String {
    let code = match QrCode::with_error_correction_level(text, EcLevel::Q) {
        Ok(code) => code,
        Err(e) => {
            warn!("Reader remote: no QR code ({e})");
            return String::new();
        }
    };
    const MARGIN: usize = 4;
    // The three eyes scanners look for.
    const EYE: usize = 7;
    let width = code.width();
    let colors = code.to_colors();
    let hole = width / 2 - QR_HOLE / 2..width / 2 + QR_HOLE / 2 + 1;
    let eyes = [(0, 0), (width - EYE, 0), (0, width - EYE)];
    let dark = |x: Option<usize>, y: Option<usize>| {
        let (Some(x), Some(y)) = (x, y) else {
            return false;
        };
        x < width
            && y < width
            && colors[y * width + x] == Color::Dark
            && !(hole.contains(&x) && hole.contains(&y))
            && !eyes
                .iter()
                .any(|(l, t)| (*l..l + EYE).contains(&x) && (*t..t + EYE).contains(&y))
    };
    let mut drawn = String::new();
    for y in 0..width {
        for x in 0..width {
            let (x, y) = (Some(x), Some(y));
            if !dark(x, y) {
                continue;
            }
            let next = |n: Option<usize>| n.and_then(|n| n.checked_add(1));
            let last = |n: Option<usize>| n.and_then(|n| n.checked_sub(1));
            let (up, right) = (dark(x, last(y)), dark(next(x), y));
            let (down, left) = (dark(x, next(y)), dark(last(x), y));
            let corner = |joined: bool, square: &str, round: &str| match joined {
                true => square.to_owned(),
                false => format!("a.5 .5 0 0 1 {round}"),
            };
            let (x, y) = (x.unwrap_or_default(), y.unwrap_or_default());
            let _ = write!(
                drawn,
                "M{} {}.5{}{}{}{}z",
                x + MARGIN,
                y + MARGIN,
                corner(up || left, "v-.5h.5", ".5-.5"),
                corner(up || right, "h.5v.5", ".5 .5"),
                corner(down || right, "v.5h-.5", "-.5 .5"),
                corner(down || left, "h-.5v-.5", "-.5-.5"),
            );
        }
    }
    for (x, y) in eyes {
        let (x, y) = (x + MARGIN, y + MARGIN);
        let _ = write!(
            drawn,
            "M{} {y}h2.6a2.2 2.2 0 0 1 2.2 2.2v2.6a2.2 2.2 0 0 1-2.2 2.2h-2.6\
             a2.2 2.2 0 0 1-2.2-2.2v-2.6a2.2 2.2 0 0 1 2.2-2.2z\
             m0 1a1.2 1.2 0 0 0-1.2 1.2v2.6a1.2 1.2 0 0 0 1.2 1.2h2.6\
             a1.2 1.2 0 0 0 1.2-1.2v-2.6a1.2 1.2 0 0 0-1.2-1.2z\
             m.6 1h1.4a.8 .8 0 0 1 .8 .8v1.4a.8 .8 0 0 1-.8 .8h-1.4\
             a.8 .8 0 0 1-.8-.8v-1.4a.8 .8 0 0 1 .8-.8z",
            x as f32 + 2.2,
        );
    }
    let size = width + 2 * MARGIN;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\">\
         <path fill=\"#fff\" d=\"M0 0h{size}v{size}H0z\"/>\
         <path fill=\"#151413\" d=\"{drawn}\"/></svg>"
    )
}

// --- The page ---

fn escaped(text: &str) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
        out
    })
}

/// The page in one language, and the policy that lets only its own style and
/// script run.
fn page(labels: &RemoteLabels) -> (Vec<u8>, String) {
    // A checkout on Windows may have CRLF, which browsers drop before hashing.
    let template = PAGE.replace("\r\n", "\n");
    let hashes = |tag: &str| {
        let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
        template
            .split(open.as_str())
            .skip(1)
            .filter_map(|rest| rest.split(close.as_str()).next())
            .map(|text| format!(" 'sha256-{}'", BASE64.encode(Sha256::digest(text))))
            .collect::<String>()
    };
    let policy = format!(
        "default-src 'none'; script-src{}; style-src{}; font-src data:; img-src data:; \
         connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        hashes("script"),
        hashes("style"),
    );

    let mut words = serde_json::to_value(labels).unwrap_or_default();
    if let Some(words) = words.as_object_mut() {
        for word in words.values_mut() {
            if let Some(text) = word.as_str() {
                *word = text.chars().take(LABEL).collect::<String>().into();
            }
        }
    }
    let language: String = labels
        .language
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(35)
        .collect();
    let direction = match labels.direction {
        Direction::Ltr => "ltr",
        Direction::Rtl => "rtl",
    };
    let title: String = labels.title.chars().take(LABEL).collect();
    let page = template
        .replace("__LANGUAGE__", &language)
        .replace("__DIRECTION__", direction)
        .replace("__TITLE__", &escaped(&title))
        .replace("__LABELS__", &escaped(&words.to_string()));
    (page.into_bytes(), policy)
}

// --- The server ---

async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|stop| *stop).await;
}

async fn serve(shared: &Arc<Shared>, listener: TcpListener, free: &mpsc::Sender<()>) {
    let mut stop = shared.stop.subscribe();
    let mut talks = JoinSet::new();
    loop {
        tokio::select! {
            biased;
            () = stopped(&mut stop) => break,
            Some(_) = talks.join_next(), if !talks.is_empty() => {}
            visitor = listener.accept() => match visitor {
                Ok((stream, from)) => {
                    // Beyond the limits it is closed without a word.
                    if let Some(place) = Place::take(shared, from) {
                        talks.spawn(talk(place, stream));
                    }
                }
                // Out of files, or a visitor already gone.
                Err(_) => sleep(Duration::from_millis(100)).await,
            },
        }
    }
    drop(listener);
    let _ = free.send(());
    let _ = timeout(GOODBYE + LOOK, async {
        while talks.join_next().await.is_some() {}
    })
    .await;
}

/// One of the few open connections.
struct Place {
    shared: Arc<Shared>,
    from: Ipv4Addr,
}

impl Place {
    fn take(shared: &Arc<Shared>, from: SocketAddr) -> Option<Self> {
        let IpAddr::V4(from) = from.ip() else {
            return None;
        };
        if !from.is_private() && from != shared.address {
            return None;
        }
        let mut open = lock(&shared.open);
        let total: usize = open.values().sum();
        let own = open.get(&from).copied().unwrap_or(0);
        if total >= CONNECTIONS || own >= FROM_ONE {
            return None;
        }
        open.insert(from, own + 1);
        Some(Self {
            shared: shared.clone(),
            from,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut open = lock(&self.shared.open);
        if let Some(own) = open.get_mut(&self.from) {
            *own -= 1;
            if *own == 0 {
                open.remove(&self.from);
            }
        }
    }
}

/// What a request may be; anything else is turned away as it is read.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Page,
    State { seen: Option<u64> },
    Do(RemoteCommand),
}

#[derive(Debug, PartialEq, Eq)]
struct Request {
    asked: Asked,
    key: Option<String>,
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    body: Vec<u8>,
    keep: bool,
}

impl Reply {
    /// Turned away, and the connection with it.
    fn no(status: &'static str) -> Self {
        Self {
            status,
            kind: "text/plain; charset=utf-8",
            body: Vec::new(),
            keep: false,
        }
    }

    fn json(body: String, keep: bool) -> Self {
        Self {
            status: "200 OK",
            kind: "application/json",
            body: body.into_bytes(),
            keep,
        }
    }

    fn closed() -> Self {
        Self::json(r#"{"closed":true}"#.into(), false)
    }
}

async fn talk(place: Place, mut stream: TcpStream) {
    let shared = &place.shared;
    let mut stop = shared.stop.subscribe();
    let _ = stream.set_nodelay(true);
    let mut buffer = vec![0; REQUEST];
    let mut known = false;
    loop {
        let patience = if known { KNOWN } else { STRANGER };
        let mut length = 0;
        let request = tokio::select! {
            biased;
            () = stopped(&mut stop) => None,
            request = timeout(patience, read(shared, &mut stream, &mut buffer, &mut length)) => {
                Some(request)
            }
        };
        let request = match request {
            Some(request) => request,
            // Over: a phone about to ask is still told so.
            None if known => {
                let rest = read(shared, &mut stream, &mut buffer, &mut length);
                timeout(GOODBYE, rest).await
            }
            None => return,
        };
        let reply = match request {
            Ok(Ok(request)) => reply(shared, request, &stream, &mut stop).await,
            Ok(Err(Some(status))) => Some(Reply::no(status)),
            // Too slow, or gone.
            Ok(Err(None)) | Err(_) => None,
        };
        let Some(reply) = reply else { return };
        let sent = timeout(WRITING, write(shared, &mut stream, &reply)).await;
        if !reply.keep || !matches!(sent, Ok(Ok(()))) {
            let _ = timeout(LOOK, stream.shutdown()).await;
            return;
        }
        known = true;
    }
}

/// Reads one request. The error is what to answer, or nothing when there is
/// nobody to answer. `length` is what has arrived, so it can go on later.
async fn read(
    shared: &Shared,
    stream: &mut TcpStream,
    buffer: &mut [u8],
    length: &mut usize,
) -> Result<Request, Option<&'static str>> {
    loop {
        if *length == buffer.len() {
            return Err(Some("431 Request Header Fields Too Large"));
        }
        match stream.read(&mut buffer[*length..]).await {
            Ok(0) | Err(_) => return Err(None),
            Ok(more) => *length += more,
        }
        if let Some(request) = understand(&buffer[..*length], &shared.host, &shared.origin)? {
            return Ok(request);
        }
    }
}

/// Nothing yet while the request is still arriving.
fn understand(
    bytes: &[u8],
    host: &str,
    origin: &str,
) -> Result<Option<Request>, Option<&'static str>> {
    const BAD: Option<&str> = Some("400 Bad Request");
    let mut headers = [httparse::EMPTY_HEADER; HEADERS];
    let mut request = httparse::Request::new(&mut headers);
    let end = match request.parse(bytes) {
        Ok(httparse::Status::Complete(end)) => end,
        Ok(httparse::Status::Partial) => return Ok(None),
        Err(httparse::Error::TooManyHeaders) => {
            return Err(Some("431 Request Header Fields Too Large"))
        }
        Err(_) => return Err(BAD),
    };
    // Nothing that is asked here has a body, and nobody asks ahead.
    if end != bytes.len() || request.version != Some(1) {
        return Err(BAD);
    }
    let one = |name: &str| -> Result<Option<&str>, Option<&'static str>> {
        let mut all = request
            .headers
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case(name));
        let first = all.next();
        if all.next().is_some() {
            return Err(BAD);
        }
        first
            .map(|h| std::str::from_utf8(h.value).map_err(|_| BAD))
            .transpose()
    };
    if one("transfer-encoding")?.is_some() || one("expect")?.is_some() {
        return Err(BAD);
    }
    if one("content-length")?.is_some_and(|length| length != "0") {
        return Err(Some("413 Content Too Large"));
    }
    if one("host")? != Some(host) {
        return Err(Some("421 Misdirected Request"));
    }
    const FORBIDDEN: Option<&str> = Some("403 Forbidden");
    let from = one("origin")?;
    if from.is_some_and(|from| from != origin) {
        return Err(FORBIDDEN);
    }
    let path = request.path.unwrap_or_default();
    let asked = match path {
        "/" => Asked::Page,
        "/state" => Asked::State {
            seen: one(SEEN)?.and_then(|seen| seen.parse().ok()),
        },
        _ => match RemoteCommand::at(path) {
            Some(command) => Asked::Do(command),
            None => return Err(Some("404 Not Found")),
        },
    };
    let method = if asked == Asked::Page { "GET" } else { "POST" };
    if request.method != Some(method) {
        return Err(Some("405 Method Not Allowed"));
    }
    // A browser always says where a POST comes from.
    if asked != Asked::Page && from.is_none() {
        return Err(FORBIDDEN);
    }
    let key = one(KEY)?.map(String::from);
    Ok(Some(Request { asked, key }))
}

async fn reply(
    shared: &Shared,
    request: Request,
    stream: &TcpStream,
    stop: &mut watch::Receiver<bool>,
) -> Option<Reply> {
    if request.asked == Asked::Page {
        return Some(Reply {
            status: "200 OK",
            kind: "text/html; charset=utf-8",
            body: shared.page.clone(),
            keep: false,
        });
    }
    let key = request.key.unwrap_or_default();
    if !bool::from(key.as_bytes().ct_eq(shared.secret.as_bytes())) {
        turn_away(shared, key.is_empty(), stop).await;
        return Some(Reply::no("403 Forbidden"));
    }
    *lock(&shared.there) = Some(Instant::now());
    if *stop.borrow() {
        return Some(Reply::closed());
    }
    match request.asked {
        Asked::Do(command) => {
            {
                // One at a time, and never faster than a hand.
                let mut last = shared.commanded.lock().await;
                if let Some(last) = *last {
                    sleep(PACE.saturating_sub(last.elapsed())).await;
                }
                if *stop.borrow() {
                    return Some(Reply::closed());
                }
                (shared.on_command)(command);
                *last = Some(Instant::now());
            }
            Some(news(shared.now()))
        }
        Asked::State { seen } => wait_for_news(shared, seen, stream, stop).await,
        Asked::Page => None,
    }
}

/// A wrong secret waits, each longer than the last, and after enough of them
/// there is nothing left to try. Without one it isn't a guess.
async fn turn_away(shared: &Shared, empty: bool, stop: &mut watch::Receiver<bool>) {
    let before = if empty {
        shared.wrong.load(Ordering::SeqCst)
    } else {
        let before = shared.wrong.fetch_add(1, Ordering::SeqCst);
        if before + 1 >= WRONG {
            warn!("Reader remote: too many wrong secrets");
            shared.stop.send_replace(true);
        }
        before
    };
    let wait = SLOWED.saturating_mul(1 << before.min(8)).min(SLOWEST);
    let _ = timeout(wait, stopped(stop)).await;
}

impl Shared {
    /// The state, with a number that grows whenever it changes.
    fn now(&self) -> (u64, RemoteState) {
        let state = (self.state)().rounded();
        let mut told = lock(&self.told);
        if told.1 != Some(state) {
            *told = (told.0 + 1, Some(state));
        }
        (told.0, state)
    }
}

fn news((number, state): (u64, RemoteState)) -> Reply {
    #[derive(Serialize)]
    struct News {
        number: u64,
        #[serde(flatten)]
        state: RemoteState,
    }
    let body = serde_json::to_string(&News { number, state }).unwrap_or_default();
    Reply::json(body, true)
}

/// A phone waiting for news, for `Remote::connected`.
struct Waiting<'a>(&'a Shared);

impl<'a> Waiting<'a> {
    fn new(shared: &'a Shared) -> Self {
        shared.waiting.fetch_add(1, Ordering::SeqCst);
        Self(shared)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        *lock(&self.0.there) = Some(Instant::now());
        self.0.waiting.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Answers as soon as there is something the phone hasn't seen. Nothing when
/// the phone has gone meanwhile.
async fn wait_for_news(
    shared: &Shared,
    seen: Option<u64>,
    stream: &TcpStream,
    stop: &mut watch::Receiver<bool>,
) -> Option<Reply> {
    let _waiting = Waiting::new(shared);
    let until = Instant::now() + NEWS;
    loop {
        let now = shared.now();
        if seen != Some(now.0) || Instant::now() >= until {
            return Some(news(now));
        }
        let mut byte = [0];
        tokio::select! {
            biased;
            () = stopped(stop) => return Some(Reply::closed()),
            // The end of it, or a request on top of this one.
            _ = stream.peek(&mut byte) => return None,
            () = sleep(LOOK) => {}
        }
    }
}

async fn write(shared: &Shared, stream: &mut TcpStream, reply: &Reply) -> std::io::Result<()> {
    let policy = if reply.kind.starts_with("text/html") {
        shared.policy.as_str()
    } else {
        "default-src 'none'; frame-ancestors 'none'"
    };
    let head = format!(
        "HTTP/1.1 {}\r\n\
         Content-Type: {}\r\n\
         Content-Length: {}\r\n\
         Connection: {}\r\n\
         Cache-Control: no-store\r\n\
         Content-Security-Policy: {policy}\r\n\
         Cross-Origin-Resource-Policy: same-origin\r\n\
         Referrer-Policy: same-origin\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\r\n",
        reply.status,
        reply.kind,
        reply.body.len(),
        if reply.keep { "keep-alive" } else { "close" },
    );
    let mut all = head.into_bytes();
    all.extend_from_slice(&reply.body);
    stream.write_all(&all).await?;
    stream.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write as _};
    use std::net::TcpStream as Socket;
    use std::time::Instant as Clock;

    const HOME: Ipv4Addr = Ipv4Addr::LOCALHOST;

    struct Reader {
        remote: Remote,
        did: Arc<Mutex<Vec<RemoteCommand>>>,
        state: Arc<Mutex<RemoteState>>,
    }

    fn labels() -> RemoteLabels {
        RemoteLabels {
            language: "en\"><script>".into(),
            title: "</title><script>alert('x')</script>&\"".into(),
            pause: "x".repeat(5000),
            ..Default::default()
        }
    }

    fn reader() -> Reader {
        let did = Arc::new(Mutex::new(Vec::new()));
        let state = Arc::new(Mutex::new(RemoteState {
            status: RemoteStatus::Listening,
            left: Some(262),
        }));
        let (doing, telling) = (did.clone(), state.clone());
        let remote = listen(
            HOME,
            &labels(),
            Box::new(move |c| lock(&doing).push(c)),
            Box::new(move || *lock(&telling)),
        )
        .unwrap();
        Reader { remote, did, state }
    }

    impl Reader {
        fn host(&self) -> &str {
            &self.remote.shared.host
        }

        fn connect(&self) -> Socket {
            let socket = Socket::connect(self.host()).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(15)))
                .unwrap();
            socket
        }

        fn request(&self, method: &str, path: &str, more: &str) -> String {
            let host = self.host();
            format!(
                "{method} {path} HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\n\
                 Content-Length: 0\r\n{more}\r\n"
            )
        }

        fn with_key(&self, path: &str) -> String {
            let key = format!("X-Kalima-Key: {}\r\n", self.remote.shared.secret);
            self.request("POST", path, &key)
        }

        /// The answer to a request on a connection of its own.
        fn ask(&self, request: &str) -> String {
            let mut socket = self.connect();
            socket.write_all(request.as_bytes()).unwrap();
            one(&mut socket)
        }
    }

    /// One answer; empty when there is none.
    fn one(socket: &mut Socket) -> String {
        let mut all = Vec::new();
        let mut byte = [0];
        while !all.ends_with(b"\r\n\r\n") {
            match socket.read(&mut byte) {
                Ok(1) => all.push(byte[0]),
                _ => return String::new(),
            }
        }
        let head = String::from_utf8(all).unwrap();
        let length = head
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .unwrap()
            .parse()
            .unwrap();
        let mut body = vec![0; length];
        socket.read_exact(&mut body).unwrap();
        head + &String::from_utf8(body).unwrap()
    }

    fn status(reply: &str) -> &str {
        reply.split(' ').nth(1).unwrap_or("none")
    }

    fn connection(name: &str, ip: [u8; 4], prefix: u8, direct: bool) -> Connection {
        Connection {
            name: name.into(),
            ip: ip.into(),
            prefix,
            direct,
            up: true,
        }
    }

    #[test]
    fn the_likeliest_address_is_first_and_others_never() {
        let all = vec![
            connection("lo0", [127, 0, 0, 1], 8, false),
            connection("vEthernet (WSL)", [172, 20, 0, 1], 20, false),
            connection("bridge100", [192, 168, 64, 1], 24, false),
            connection("docker0", [172, 17, 0, 1], 16, false),
            connection("utun4", [10, 8, 0, 2], 24, true),
            connection("NordLynx", [10, 5, 0, 2], 16, false),
            connection("Some tunnel", [10, 6, 0, 2], 32, false),
            connection("en5", [169, 254, 3, 4], 16, false),
            connection("eth1", [203, 0, 113, 9], 24, false),
            connection("tailscale0", [100, 100, 1, 1], 10, false),
            connection("Ethernet", [10, 0, 0, 7], 24, false),
            connection("Wi-Fi", [192, 168, 1, 20], 24, false),
            Connection {
                up: false,
                ..connection("Ethernet 2", [192, 168, 9, 9], 24, false)
            },
        ];
        let names = |way_out: Option<[u8; 4]>| -> Vec<String> {
            likeliest(all.clone(), way_out.map(Into::into))
                .into_iter()
                .map(|c| c.name)
                .collect()
        };
        let made_up = ["vEthernet (WSL)", "bridge100", "docker0"];
        // Through a VPN the way out says nothing: wireless first.
        assert_eq!(names(Some([10, 8, 0, 2]))[..2], ["Wi-Fi", "Ethernet"]);
        assert_eq!(names(Some([10, 0, 0, 7]))[..2], ["Ethernet", "Wi-Fi"]);
        // The way out of a virtual switch is still not where a phone is.
        assert_eq!(names(Some([172, 20, 0, 1]))[..2], ["Wi-Fi", "Ethernet"]);
        assert_eq!(names(None)[2..], made_up);
    }

    #[test]
    fn only_an_address_of_the_local_network_will_do() {
        for ip in [
            [0, 0, 0, 0],
            [127, 0, 0, 1],
            [8, 8, 8, 8],
            [100, 64, 0, 1],
            [169, 254, 1, 1],
            [10, 255, 255, 254],
        ] {
            let no = start(
                ip.into(),
                labels(),
                |_| {},
                || RemoteState {
                    status: RemoteStatus::Paused,
                    left: None,
                },
            );
            assert_eq!(no.err().as_deref(), Some("no_network"), "{ip:?}");
        }
        // With a network, for real, and only there.
        if let Some(found) = addresses().first() {
            let ip: Ipv4Addr = found.address.parse().unwrap();
            let state = || RemoteState {
                status: RemoteStatus::Paused,
                left: None,
            };
            let remote = start(ip, labels(), |_| {}, state).unwrap();
            assert!(remote.running() && remote.reachable());
            let port = remote.shared.host.rsplit(':').next().unwrap();
            assert!(Socket::connect(&remote.shared.host).is_ok());
            assert!(Socket::connect(format!("127.0.0.1:{port}")).is_err());
        }
    }

    #[test]
    fn a_phone_moves_and_pauses_it() {
        let reader = reader();
        // One connection for all of it.
        let mut socket = reader.connect();
        for path in ["/pause", "/go-on", "/back", "/on", "/top"] {
            socket.write_all(reader.with_key(path).as_bytes()).unwrap();
            let reply = one(&mut socket);
            assert_eq!(status(&reply), "200");
            assert!(
                reply.ends_with(r#"{"number":1,"status":"listening","left":265}"#),
                "{reply}"
            );
        }
        use RemoteCommand::*;
        assert_eq!(*lock(&reader.did), [Pause, GoOn, Back, On, Top]);
        assert!(reader.remote.connected());
    }

    #[test]
    fn news_come_when_there_are_some() {
        let reader = reader();
        let first = reader.ask(&reader.with_key("/state"));
        assert!(first.contains(r#""number":1"#), "{first}");

        let mut socket = reader.connect();
        let key = format!("X-Kalima-Key: {}\r\n", reader.remote.shared.secret);
        let wait = reader.request("POST", "/state", &format!("{key}X-Kalima-Seen: 1\r\n"));
        socket.write_all(wait.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(400));
        // Less time left, but not by enough to say so.
        lock(&reader.state).left = Some(261);
        std::thread::sleep(Duration::from_millis(400));
        assert!(reader.remote.connected());
        let since = Clock::now();
        lock(&reader.state).status = RemoteStatus::Paused;
        let news = one(&mut socket);
        assert!(since.elapsed() < NEWS / 3);
        assert!(
            news.ends_with(r#"{"number":2,"status":"paused","left":265}"#),
            "{news}"
        );
    }

    #[test]
    fn nothing_new_is_said_so_in_the_end() {
        let reader = reader();
        reader.ask(&reader.with_key("/state"));
        let key = format!("X-Kalima-Key: {}\r\n", reader.remote.shared.secret);
        let wait = reader.request("POST", "/state", &format!("{key}X-Kalima-Seen: 1\r\n"));
        let since = Clock::now();
        assert!(reader.ask(&wait).contains(r#""number":1"#));
        assert!(since.elapsed() >= NEWS - LOOK);
    }

    #[test]
    fn dropping_it_says_goodbye_and_frees_the_port() {
        let reader = reader();
        let host = reader.host().to_string();
        let key = format!("X-Kalima-Key: {}\r\n", reader.remote.shared.secret);
        reader.ask(&reader.with_key("/state"));
        let mut waiting = reader.connect();
        let wait = reader.request("POST", "/state", &format!("{key}X-Kalima-Seen: 1\r\n"));
        waiting.write_all(wait.as_bytes()).unwrap();
        // Known, and between two questions.
        let mut between = reader.connect();
        between
            .write_all(reader.with_key("/on").as_bytes())
            .unwrap();
        one(&mut between);
        let late = reader.with_key("/pause");
        std::thread::sleep(Duration::from_millis(200));

        let Reader { remote, did, .. } = reader;
        let since = Clock::now();
        drop(remote);
        assert!(since.elapsed() < Duration::from_secs(1));
        between.write_all(late.as_bytes()).unwrap();
        assert!(one(&mut between).ends_with(r#"{"closed":true}"#));
        assert!(one(&mut waiting).ends_with(r#"{"closed":true}"#));
        // Last: Windows takes two seconds to say that nobody is there, longer
        // than a goodbye.
        assert!(std::net::TcpListener::bind(&host).is_ok());
        assert!(Socket::connect(&host).is_err());
        // Told so, not obeyed.
        assert_eq!(*lock(&did), [RemoteCommand::On]);
    }

    /// Whoever is connected, and however they behave.
    #[test]
    fn nothing_of_it_stays_behind() {
        let mut gone = Vec::new();
        let mut clients = Vec::new();
        let mut old = String::new();
        for _ in 0..30 {
            let reader = reader();
            let host = reader.host().to_string();
            // The secret of the one before is as wrong as any.
            if !old.is_empty() {
                let key = format!("X-Kalima-Key: {old}\r\n");
                let mut late = reader.connect();
                let request = reader.request("POST", "/on", &key);
                late.write_all(request.as_bytes()).unwrap();
                clients.push(late);
            }
            old = reader.remote.shared.secret.clone();
            let key = format!("X-Kalima-Key: {old}\r\n");
            let begun = format!("GET / HTTP/1.1\r\nHost: {host}\r\n");
            // One silent, one half done, one that never reads its answer, and
            // one waiting for news.
            for says in [
                String::new(),
                begun.clone(),
                begun + "\r\n",
                reader.request("POST", "/state", &format!("{key}X-Kalima-Seen: 1\r\n")),
            ] {
                let mut client = reader.connect();
                client.write_all(says.as_bytes()).unwrap();
                clients.push(client);
            }
            std::thread::sleep(Duration::from_millis(20));
            gone.push(Arc::downgrade(&reader.remote.shared));
            let Reader { remote, did, .. } = reader;
            drop(remote);
            assert!(lock(&did).is_empty());
        }
        // The thread holds it until the last connection is done with.
        std::thread::sleep(GOODBYE + LOOK + Duration::from_millis(500));
        assert!(gone.iter().all(|shared| shared.upgrade().is_none()));
    }

    /// Somebody hammering at it doesn't keep the phone from pausing.
    #[test]
    fn a_flood_does_not_hold_up_a_phone() {
        let reader = reader();
        let mut phone = reader.connect();
        phone.write_all(reader.with_key("/on").as_bytes()).unwrap();
        one(&mut phone);
        let page = format!("GET / HTTP/1.1\r\nHost: {}\r\n\r\n", reader.host());
        let until = Clock::now() + Duration::from_secs(2);
        let mut slowest = Duration::ZERO;
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    while Clock::now() < until {
                        if let Ok(mut socket) = Socket::connect(reader.host()) {
                            let _ = socket.write_all(page.as_bytes());
                            let _ = socket.read(&mut [0; 512]);
                        }
                    }
                });
            }
            while Clock::now() < until {
                let since = Clock::now();
                phone
                    .write_all(reader.with_key("/pause").as_bytes())
                    .unwrap();
                assert_eq!(status(&one(&mut phone)), "200");
                slowest = slowest.max(since.elapsed());
            }
        });
        assert!(slowest < Duration::from_secs(1), "{slowest:?}");
    }

    /// The reader ends itself while one of its locks is held, and even from
    /// inside a command.
    #[test]
    fn dropping_it_never_hangs() {
        let session = Arc::new(Mutex::new(()));
        let held = session.clone();
        let remote = listen(
            HOME,
            &labels(),
            Box::new(|_| {}),
            Box::new(move || {
                let _held = lock(&held);
                RemoteState {
                    status: RemoteStatus::Steady,
                    left: None,
                }
            }),
        )
        .unwrap();
        let mut socket = Socket::connect(&remote.shared.host).unwrap();
        let host = &remote.shared.host;
        let key = &remote.shared.secret;
        let guard = lock(&session);
        write!(
            socket,
            "POST /state HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\n\
             X-Kalima-Key: {key}\r\n\r\n"
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(200));
        let since = Clock::now();
        drop(remote);
        assert!(since.elapsed() < Duration::from_secs(1));
        drop(guard);

        let own: Arc<Mutex<Option<Remote>>> = Arc::default();
        let inside = own.clone();
        let (done, finished) = mpsc::channel();
        let remote = listen(
            HOME,
            &labels(),
            Box::new(move |_| {
                drop(lock(&inside).take());
                let _ = done.send(());
            }),
            Box::new(|| RemoteState {
                status: RemoteStatus::Steady,
                left: None,
            }),
        )
        .unwrap();
        let mut socket = Socket::connect(&remote.shared.host).unwrap();
        let (host, key) = (remote.shared.host.clone(), remote.shared.secret.clone());
        *lock(&own) = Some(remote);
        write!(
            socket,
            "POST /on HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\n\
             X-Kalima-Key: {key}\r\n\r\n"
        )
        .unwrap();
        assert!(finished.recv_timeout(Duration::from_secs(2)).is_ok());
    }

    #[test]
    fn wrong_secrets_are_slowed_and_then_it_is_over() {
        let reader = reader();
        let wrong = reader.request(
            "POST",
            "/pause",
            "X-Kalima-Key: 00000000000000000000000000000000\r\n",
        );
        let since = Clock::now();
        assert_eq!(status(&reader.ask(&wrong)), "403");
        assert!(since.elapsed() >= SLOWED);
        let since = Clock::now();
        assert_eq!(status(&reader.ask(&wrong)), "403");
        assert!(since.elapsed() >= SLOWED * 2);
        // The right one is never slowed.
        let since = Clock::now();
        assert_eq!(status(&reader.ask(&reader.with_key("/on"))), "200");
        assert!(since.elapsed() < SLOWED * 3);
        // None at all is not a guess.
        for _ in 0..2 {
            assert_eq!(
                status(&reader.ask(&reader.request("POST", "/on", ""))),
                "403"
            );
        }
        assert_eq!(reader.remote.shared.wrong.load(Ordering::SeqCst), 2);
        // Many at once get no further.
        let before = WRONG - 6;
        reader.remote.shared.wrong.store(before, Ordering::SeqCst);
        std::thread::scope(|s| {
            for _ in 0..5 {
                s.spawn(|| {
                    while reader.remote.running() {
                        if let Ok(mut socket) = Socket::connect(reader.host()) {
                            let _ = socket.write_all(wrong.as_bytes());
                            one(&mut socket);
                        }
                    }
                });
            }
        });
        let tried = reader.remote.shared.wrong.load(Ordering::SeqCst);
        assert!((WRONG..WRONG + 6).contains(&tried), "{tried}");
        std::thread::sleep(Duration::from_millis(100));
        assert!(!reader.remote.connected());
        assert!(Socket::connect(reader.host()).is_err());
        assert_eq!(*lock(&reader.did), [RemoteCommand::On]);
    }

    #[test]
    fn everything_else_is_turned_away() {
        let reader = reader();
        let host = reader.host().to_string();
        let port = host.rsplit(':').next().unwrap();
        let key = format!("X-Kalima-Key: {}\r\n", reader.remote.shared.secret);
        let good = reader.with_key("/pause");
        let raw = |request: String, want: &str| {
            let reply = reader.ask(&request);
            assert_eq!(status(&reply), want, "{request:?}");
        };
        // A name pointed at this computer, or none.
        raw(
            good.replacen(
                &format!("Host: {host}"),
                &format!("Host: evil.test:{port}"),
                1,
            ),
            "421",
        );
        raw(
            good.replacen(&format!("Host: {host}"), "Host: 127.0.0.1", 1),
            "421",
        );
        raw(good.replacen(&format!("Host: {host}\r\n"), "", 1), "421");
        // Another website, one that hides, and none.
        for from in ["Origin: http://evil.test", "Origin: null"] {
            raw(
                good.replacen(&format!("Origin: http://{host}"), from, 1),
                "403",
            );
        }
        raw(
            good.replacen(&format!("Origin: http://{host}\r\n"), "", 1),
            "403",
        );
        // Asking first, as browsers do for others: no.
        raw(reader.request("OPTIONS", "/pause", ""), "405");
        raw(reader.request("GET", "/pause", &key), "405");
        raw(reader.request("GET", "/state", &key), "405");
        raw(reader.request("POST", "/", &key), "405");
        raw(reader.request("HEAD", "/", ""), "405");
        for path in ["/?a", "/pause/", "/pause?x=1", "/PAUSE", "/script", "*"] {
            raw(reader.request("POST", path, &key), "404");
        }
        // Said twice.
        for twice in [&format!("Host: {host}\r\n"), &key] {
            raw(
                reader.request("POST", "/pause", &format!("{key}{twice}")),
                "400",
            );
        }
        // Text, in any way it can be sent.
        raw(good.replacen("Length: 0", "Length: 5", 1) + "hello", "400");
        raw(good.replacen("Length: 0", "Length: 5", 1), "413");
        raw(
            good.replacen("Length: 0", "Length: 99999999999999999999", 1),
            "413",
        );
        raw(
            good.replacen("Length: 0", "Length: 0\r\nContent-Length: 0", 1),
            "400",
        );
        raw(
            good.replacen("Content-Length: 0", "Transfer-Encoding: chunked", 1),
            "400",
        );
        raw(
            reader.request("POST", "/on", &format!("{key}Expect: 100-continue\r\n")),
            "400",
        );
        raw(good.replacen("HTTP/1.1", "HTTP/1.0", 1), "400");
        raw(good.clone() + &good, "400");
        // Too much of it.
        raw(reader.request("POST", "/on", &"A: b\r\n".repeat(40)), "431");
        raw(
            reader.request("POST", "/on", &format!("A: {}\r\n", "b".repeat(9000))),
            "431",
        );
        raw(format!("GET /{} HTTP/1.1\r\n", "a".repeat(9000)), "431");
        // Not even http: a browser that tries https first hears so at once.
        let since = Clock::now();
        let mut socket = reader.connect();
        socket
            .write_all(&[0x16, 3, 1, 2, 0, 1, 0, 1, 0xfc, 3, 3])
            .unwrap();
        assert_eq!(status(&one(&mut socket)), "400");
        assert!(since.elapsed() < STRANGER / 3);
        assert!(lock(&reader.did).is_empty());
        assert_eq!(reader.remote.shared.wrong.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn noise_never_breaks_it() {
        let reader = reader();
        let good = reader.with_key("/on").into_bytes();
        let host = reader.host();
        let origin = format!("http://{host}");
        let mut random = 7u32;
        let mut next = move || {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random as usize
        };
        for _ in 0..20_000 {
            let mut bytes = good.clone();
            for _ in 0..1 + next() % 4 {
                let at = next() % bytes.len();
                match next() % 3 {
                    0 => bytes[at] = next() as u8,
                    1 => bytes.truncate(at.max(1)),
                    _ => bytes.insert(at, next() as u8),
                }
            }
            let _ = understand(&bytes, host, &origin);
        }
        // In pieces it is the same request, and never done early.
        for end in 0..good.len() {
            assert_eq!(understand(&good[..end], host, &origin), Ok(None));
        }
        assert!(matches!(
            understand(&good, host, &origin),
            Ok(Some(Request {
                asked: Asked::Do(RemoteCommand::On),
                ..
            }))
        ));
    }

    #[test]
    fn slow_and_many_clients_hold_nothing() {
        let reader = reader();
        // One that says a little now and then, and those that say nothing.
        let mut slow = reader.connect();
        let silent: Vec<_> = (0..20).map(|_| reader.connect()).collect();
        std::thread::sleep(Duration::from_millis(200));
        assert!(lock(&reader.remote.shared.open).values().sum::<usize>() <= FROM_ONE);
        // Beyond the limit they are closed at once.
        let mut byte = [0];
        assert!(matches!((&silent[19]).read(&mut byte), Ok(0) | Err(_)));
        let since = Clock::now();
        for part in "POST /on HTTP/1.1\r\n".bytes().cycle() {
            if slow.write_all(&[part]).is_err() || since.elapsed() > STRANGER * 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        assert!(since.elapsed() < STRANGER + Duration::from_secs(2));
        assert!(lock(&reader.remote.shared.open).is_empty());
        assert_eq!(status(&reader.ask(&reader.with_key("/on"))), "200");
    }

    #[test]
    fn the_page_lets_nothing_else_in() {
        let reader = reader();
        let host = reader.host();
        // As typed into a browser: no origin, no secret.
        let page = reader.ask(&format!("GET / HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert_eq!(status(&page), "200");
        for header in [
            "Cache-Control: no-store",
            "X-Content-Type-Options: nosniff",
            "X-Frame-Options: DENY",
            "default-src 'none'; script-src 'sha256-",
            "frame-ancestors 'none'",
        ] {
            assert!(page.contains(header), "{header}");
        }
        assert!(!page.contains(&reader.remote.shared.secret));
        assert!(!page.contains("__"));
        assert!(!page.contains("alert('x')"));
        assert!(page.contains("lang=\"enscript\""));
        assert!(page.contains(&"x".repeat(LABEL)));
        assert!(!page.contains(&"x".repeat(LABEL + 1)));
        // Nothing from outside: the only addresses are names of formats and
        // where the typeface is from.
        for (at, _) in page.match_indices("http") {
            let rest = &page[at..];
            assert!(
                rest.starts_with("http://www.w3.org/2000/svg")
                    || rest.starts_with("https://github.com/Gue3bara")
                    || !rest.starts_with("http://") && !rest.starts_with("https://"),
                "{}",
                &rest[..60]
            );
        }
        // One hash for the script, and one for each style.
        let policy = page
            .lines()
            .find(|l| l.starts_with("Content-Security-Policy"))
            .unwrap();
        assert_eq!(policy.matches("sha256-").count(), 3);
    }

    #[test]
    fn the_link_is_new_each_time_and_its_code_can_be_read() {
        let (one, other) = (reader(), reader());
        assert_ne!(one.remote.shared.secret, other.remote.shared.secret);
        let (origin, secret) = one.remote.url().split_once("/#").unwrap();
        assert_eq!(origin, format!("http://{}", one.host()));
        assert_eq!(secret.len(), 32);
        assert!(secret.bytes().all(|b| b.is_ascii_hexdigit()));
        let svg = one.remote.qr_svg();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        assert!(!svg.contains(secret));
        // The longest link there can be.
        let long = format!("http://192.168.100.100:65535/#{}", "0".repeat(32));
        assert!(!qr(&long).is_empty());
        // Finder eyes and the empty middle stay where scanners expect them,
        // and what is missing is far within what the code can do without.
        let width = QrCode::with_error_correction_level(&long, EcLevel::Q)
            .unwrap()
            .width();
        assert!(QR_HOLE % 2 == 1 && QR_HOLE * QR_HOLE * 12 < width * width);
        assert_eq!(qr(&"x".repeat(5000)), "");
    }

    #[test]
    fn time_left_is_rounded_without_overflow() {
        let left = |status, left| {
            let state = RemoteState { status, left };
            state.rounded().left
        };
        assert_eq!(left(RemoteStatus::Listening, Some(261)), Some(265));
        assert_eq!(
            left(RemoteStatus::Listening, Some(u32::MAX)),
            Some(u32::MAX)
        );
        assert_eq!(left(RemoteStatus::Steady, Some(61)), Some(61));
        assert_eq!(left(RemoteStatus::Paused, Some(0)), Some(0));
        assert_eq!(left(RemoteStatus::Paused, None), None);
    }
}

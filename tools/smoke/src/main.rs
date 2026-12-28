//! Drives the release site in Firefox and reports startup failures.

use std::{
    env,
    error::Error,
    ffi::OsString,
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use fantoccini::{Client, ClientBuilder};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    sync::mpsc,
    time::{sleep, timeout},
};
use tokio_tungstenite::tungstenite::Message;

const ORIGIN: &str = "http://127.0.0.1:8080";
const DRIVER_ORIGIN: &str = "http://127.0.0.1:4444";
const SERVER_PORT: u16 = 8080;
const DRIVER_PORT: u16 = 4444;
const BUILD_TIMEOUT: Duration = Duration::from_secs(600);
const DRIVER_TIMEOUT: Duration = Duration::from_secs(30);
const READY_TIMEOUT: Duration = Duration::from_secs(60);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Errors produced by the smoke harness.
type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Child processes stopped when the harness exits.
#[derive(Default)]
struct Processes(Vec<Child>);

impl Processes {
    /// Starts a process and returns its guard index.
    fn spawn(&mut self, command: &mut Command) -> Result<usize> {
        self.0.push(command.stdin(Stdio::null()).spawn()?);
        Ok(self.0.len() - 1)
    }

    /// Returns one guarded process.
    fn child_mut(&mut self, index: usize) -> &mut Child {
        &mut self.0[index]
    }
}

impl Drop for Processes {
    fn drop(&mut self) {
        for child in self.0.iter_mut().rev() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Waits for a child process to open its local TCP port.
async fn wait_for_port(child: &mut Child, port: u16, limit: Duration) -> Result<()> {
    let deadline = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait()? {
            return Err(format!("process for port {port} exited early with {status}").into());
        }
        if TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("timed out waiting for port {port}").into());
        }
        sleep(POLL_INTERVAL).await;
    }
}

/// Polls a JavaScript predicate until it confirms application readiness.
async fn wait_until(client: &Client, script: &str, description: &str) -> Result<()> {
    let waiting = async {
        loop {
            if client.execute(script, vec![]).await?.as_bool() == Some(true) {
                return Ok(());
            }
            sleep(POLL_INTERVAL).await;
        }
    };
    timeout(READY_TIMEOUT, waiting)
        .await
        .map_err(|_| format!("timed out waiting for {description}"))?
}

/// Returns the repository root for the nested harness.
fn project_root() -> Result<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?)
}

/// Selects geckodriver from the environment, a local tools directory, or PATH.
fn geckodriver(root: &Path) -> OsString {
    if let Some(path) = env::var_os("GECKODRIVER") {
        return path;
    }
    let executable = if cfg!(windows) {
        "geckodriver.exe"
    } else {
        "geckodriver"
    };
    let local = root.join(".tools").join(executable);
    if local.exists() {
        local.into_os_string()
    } else {
        OsString::from("geckodriver")
    }
}

/// Starts the release server and Firefox driver.
async fn start_processes(root: &Path) -> Result<Processes> {
    let mut processes = Processes::default();
    let server = processes.spawn(
        Command::new(env::var_os("TRUNK").unwrap_or_else(|| OsString::from("trunk")))
            .current_dir(root)
            .args([
                "serve",
                "--release",
                "--address",
                "127.0.0.1",
                "--port",
                "8080",
                "--open=false",
                "--no-autoreload",
            ]),
    )?;
    wait_for_port(processes.child_mut(server), SERVER_PORT, BUILD_TIMEOUT).await?;

    let driver = processes.spawn(Command::new(geckodriver(root)).args([
        "--host",
        "127.0.0.1",
        "--port",
        "4444",
    ]))?;
    wait_for_port(processes.child_mut(driver), DRIVER_PORT, DRIVER_TIMEOUT).await?;
    Ok(processes)
}

/// Opens a Firefox session with `BiDi` enabled.
async fn connect_browser() -> Result<Client> {
    let mut firefox_options = serde_json::Map::new();
    let args = if env::var_os("DISPLAY").is_some() {
        Vec::new()
    } else {
        vec![json!("-headless")]
    };
    firefox_options.insert("args".into(), Value::Array(args));
    firefox_options.insert(
        "prefs".into(),
        json!({
            "gfx.webrender.software": true,
            "webgl.disabled": false,
            "webgl.force-enabled": true,
            "webgl.forbid-software": false
        }),
    );
    if let Some(binary) = env::var_os("FIREFOX_BINARY") {
        firefox_options.insert(
            "binary".into(),
            json!(binary.to_string_lossy().into_owned()),
        );
    }

    let mut capabilities = serde_json::Map::new();
    capabilities.insert("browserName".into(), json!("firefox"));
    capabilities.insert("webSocketUrl".into(), json!(true));
    capabilities.insert("moz:firefoxOptions".into(), Value::Object(firefox_options));

    let client = ClientBuilder::rustls()?
        .capabilities(capabilities)
        .connect(DRIVER_ORIGIN)
        .await?;
    client.set_window_size(1280, 720).await?;
    Ok(client)
}

/// Subscribes to Firefox console and network events before navigation.
async fn subscribe_events(
    socket_url: String,
) -> Result<(mpsc::UnboundedReceiver<Value>, tokio::task::JoinHandle<()>)> {
    let (mut socket, _) = tokio_tungstenite::connect_async(socket_url).await?;
    let subscribe = json!({
        "id": 1,
        "method": "session.subscribe",
        "params": {
            "events": [
                "log.entryAdded",
                "network.responseCompleted",
                "network.fetchError"
            ]
        }
    });
    socket
        .send(Message::Text(subscribe.to_string().into()))
        .await?;

    let mut pending_events = Vec::new();
    loop {
        let message = timeout(Duration::from_secs(10), socket.next())
            .await
            .map_err(|_| "timed out subscribing to Firefox events")?
            .ok_or("Firefox closed the BiDi socket")??;
        if !message.is_text() {
            continue;
        }
        let event: Value = serde_json::from_str(&message.into_text()?)?;
        if event["id"].as_u64() == Some(1) {
            if event["type"] == "error" {
                return Err(format!("Firefox event subscription failed: {event}").into());
            }
            break;
        }
        if event["method"].is_string() {
            pending_events.push(event);
        }
    }

    let (event_sink, event_receiver) = mpsc::unbounded_channel();
    for event in pending_events {
        event_sink.send(event)?;
    }
    let event_task = tokio::spawn(async move {
        while let Some(message) = socket.next().await {
            match message {
                Ok(Message::Text(text)) => match serde_json::from_str::<Value>(&text) {
                    Ok(event) if event["method"].is_string() => {
                        if event_sink.send(event).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(error) => eprintln!("invalid Firefox event: {error}"),
                },
                Ok(_) => {}
                Err(error) => {
                    eprintln!("Firefox event stream failed: {error}");
                    break;
                }
            }
        }
    });
    Ok((event_receiver, event_task))
}

/// Validates the browser events captured during startup.
fn validate_events(events: Vec<Value>) -> Result<()> {
    let mut runtime_errors = Vec::new();
    let mut asset_failures = Vec::new();
    let mut wasm_loaded = false;

    for event in events {
        match event["method"].as_str() {
            Some("log.entryAdded") => {
                let entry = &event["params"]["entry"];
                if entry["level"] == "error" {
                    runtime_errors.push(
                        entry["text"]
                            .as_str()
                            .map_or_else(|| entry.to_string(), ToOwned::to_owned),
                    );
                }
            }
            Some("network.responseCompleted") => {
                let response = &event["params"]["response"];
                let url = response["url"].as_str().unwrap_or_default();
                if !url.starts_with(ORIGIN) {
                    continue;
                }
                let status = response["status"].as_u64().unwrap_or_default();
                if status >= 400 {
                    asset_failures.push(format!("{status} {url}"));
                }
                if (200..300).contains(&status)
                    && url.split('?').next().is_some_and(|path| {
                        Path::new(path)
                            .extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("wasm"))
                    })
                {
                    wasm_loaded = true;
                }
            }
            Some("network.fetchError") => {
                let params = &event["params"];
                let url = params["request"]["url"].as_str().unwrap_or_default();
                if url.starts_with(ORIGIN) {
                    asset_failures.push(format!(
                        "{} {url}",
                        params["errorText"].as_str().unwrap_or("request failed")
                    ));
                }
            }
            _ => {}
        }
    }

    if !wasm_loaded {
        return Err("no successful WASM response was observed".into());
    }
    if !asset_failures.is_empty() {
        return Err(format!("asset failures: {asset_failures:#?}").into());
    }
    if !runtime_errors.is_empty() {
        return Err(format!("browser errors: {runtime_errors:#?}").into());
    }
    Ok(())
}

/// Runs the Firefox startup check.
#[tokio::main]
async fn main() -> Result<()> {
    let root = project_root()?;
    let _processes = start_processes(&root).await?;
    let client = connect_browser().await?;
    let socket_url = client
        .capabilities()
        .and_then(|capabilities| capabilities.get("webSocketUrl"))
        .and_then(Value::as_str)
        .ok_or("Firefox did not return a WebDriver BiDi socket URL")?
        .to_owned();

    let (mut event_receiver, event_task) = subscribe_events(socket_url).await?;

    client.goto(ORIGIN).await?;
    wait_until(
        &client,
        r#"
            const canvas = document.querySelector("canvas");
            return canvas !== null &&
                canvas.width >= window.innerWidth &&
                canvas.height >= window.innerHeight;
        "#,
        "the GPUI canvas",
    )
    .await?;
    client
        .execute_async(
            r"
                const done = arguments[arguments.length - 1];
                document.fonts.ready.then(() => {
                    requestAnimationFrame(() => requestAnimationFrame(() => done(true)));
                });
            ",
            vec![],
        )
        .await?;

    let webgpu = client
        .execute("return typeof navigator.gpu !== 'undefined'", vec![])
        .await?
        .as_bool()
        .unwrap_or(false);
    println!("WebGPU available: {webgpu}");

    event_task.abort();
    let _ = event_task.await;
    let mut events = Vec::new();
    while let Ok(event) = event_receiver.try_recv() {
        events.push(event);
    }
    let validation = validate_events(events);
    client.close().await?;
    validation?;
    println!("Firefox release smoke test passed");
    Ok(())
}

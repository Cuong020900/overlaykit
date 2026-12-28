use crate::settings::{Animations, Settings};
use crate::{overlay, tray};
use overlay_core::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, oneshot};

const RATE: f64 = 100.0;
const BURST: f64 = 200.0;
const RENDER_WAIT: Duration = Duration::from_millis(500);

pub struct Origin {
    pub session: String,
    pub connection: u64,
}

#[derive(Clone, Serialize)]
pub struct Snapshot {
    revision: u64,
    animations: Animations,
    max_fps: u32,
    stroke_color: String,
    stroke_width: f64,
    font_size: f64,
    annotations: Vec<Annotation>,
}

type Reply = oneshot::Sender<Result<Value>>;

enum Message {
    Execute(Command, Origin, Reply),
    Snapshot(String, oneshot::Sender<Snapshot>),
    Rendered(String, u64),
    Topology(Topology),
    Settings(Box<Settings>),
    Connected,
    Disconnected(u64),
    SetPaused(bool),
    TogglePaused,
    SetVisible(bool),
    ToggleVisible,
    ClearAll,
    SetDrawing(bool),
    ToggleDrawing,
    DrawCreate(String, Value, oneshot::Sender<Result<()>>),
    DrawUndo,
}

#[derive(Clone)]
pub struct Controller {
    tx: mpsc::Sender<Message>,
}

struct Pending {
    revision: u64,
    displays: Touched,
    value: Value,
    reply: Reply,
    deadline: Instant,
}

struct Actor {
    app: AppHandle,
    scene: Scene,
    settings: Settings,
    paused: bool,
    visible: bool,
    drawing: bool,
    clients: usize,
    buckets: HashMap<u64, (f64, Instant)>,
    pending: Vec<Pending>,
}

impl Controller {
    pub fn start(app: AppHandle, topology: Topology, settings: Settings) -> Self {
        let (tx, rx) = mpsc::channel(256);
        let scene = Scene::new(topology, settings.duration_ms);
        let actor = Actor {
            app,
            scene,
            settings,
            paused: false,
            visible: true,
            drawing: false,
            clients: 0,
            buckets: HashMap::new(),
            pending: vec![],
        };
        tauri::async_runtime::spawn(actor.run(rx));
        Self { tx }
    }

    pub async fn execute(&self, command: Command, origin: Origin) -> Result<Value> {
        let (reply, answer) = oneshot::channel();
        self.tx
            .try_send(Message::Execute(command, origin, reply))
            .map_err(|_| OverlayError::new(ErrorCode::RateLimited, "command queue is full"))?;
        answer
            .await
            .unwrap_or_else(|_| Err(OverlayError::new(ErrorCode::Unavailable, "the application is shutting down")))
    }

    pub async fn snapshot(&self, display: &str) -> Option<Snapshot> {
        let (reply, answer) = oneshot::channel();
        self.tx.send(Message::Snapshot(display.into(), reply)).await.ok()?;
        answer.await.ok()
    }

    async fn send(&self, message: Message) {
        let _ = self.tx.send(message).await;
    }

    pub async fn rendered(&self, display: &str, revision: u64) {
        self.send(Message::Rendered(display.into(), revision)).await;
    }

    pub async fn connected(&self) {
        self.send(Message::Connected).await;
    }

    pub async fn disconnected(&self, connection: u64) {
        self.send(Message::Disconnected(connection)).await;
    }

    pub async fn settings(&self, settings: Settings) {
        self.send(Message::Settings(Box::new(settings))).await;
    }

    pub fn topology(&self, topology: Topology) {
        self.post(Message::Topology(topology));
    }

    pub fn set_paused(&self, paused: bool) {
        self.post(Message::SetPaused(paused));
    }

    pub fn toggle_paused(&self) {
        self.post(Message::TogglePaused);
    }

    pub fn set_visible(&self, visible: bool) {
        self.post(Message::SetVisible(visible));
    }

    pub fn toggle_visible(&self) {
        self.post(Message::ToggleVisible);
    }

    pub fn clear_all(&self) {
        self.post(Message::ClearAll);
    }

    pub fn set_drawing(&self, drawing: bool) {
        self.post(Message::SetDrawing(drawing));
    }

    pub fn toggle_drawing(&self) {
        self.post(Message::ToggleDrawing);
    }

    pub fn draw_undo(&self) {
        self.post(Message::DrawUndo);
    }

    pub async fn draw_create(&self, display: &str, annotation: Value) -> Result<()> {
        let (reply, answer) = oneshot::channel();
        self.send(Message::DrawCreate(display.into(), annotation, reply)).await;
        answer
            .await
            .unwrap_or_else(|_| Err(OverlayError::new(ErrorCode::Unavailable, "the application is shutting down")))
    }

    fn post(&self, message: Message) {
        let tx = self.tx.clone();
        tauri::async_runtime::spawn(async move { tx.send(message).await });
    }
}

impl Actor {
    async fn run(mut self, mut rx: mpsc::Receiver<Message>) {
        loop {
            let deadline = self.scene.next_deadline().into_iter().chain(self.pending.iter().map(|p| p.deadline)).min();
            let timer = async {
                match deadline {
                    Some(d) => tokio::time::sleep_until(d.into()).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                message = rx.recv() => match message {
                    Some(message) => self.handle(message),
                    None => return,
                },
                _ = timer => {}
            }
            let now = Instant::now();
            let expired = self.scene.expire(now);
            self.publish(&expired);
            for p in self.pending.extract_if(.., |p| p.deadline <= now) {
                let _ = p.reply.send(Ok(with(p.value, "rendered", json!(false))));
            }
        }
    }

    fn handle(&mut self, message: Message) {
        match message {
            Message::Execute(command, origin, reply) => self.execute(command, origin, reply),
            Message::Snapshot(display, reply) => {
                let _ = reply.send(self.snapshot(&display));
            }
            Message::Rendered(display, revision) => {
                for p in &mut self.pending {
                    if revision >= p.revision {
                        p.displays.remove(&display);
                    }
                }
                for p in self.pending.extract_if(.., |p| p.displays.is_empty()) {
                    let _ = p.reply.send(Ok(with(p.value, "rendered", json!(true))));
                }
            }
            Message::Topology(topology) => {
                self.draw(false);
                if self.scene.set_topology(topology) {
                    self.publish_all();
                }
            }
            Message::Settings(settings) => {
                self.scene.default_duration_ms = settings.duration_ms;
                self.settings = *settings;
                self.publish_all();
            }
            Message::Connected => {
                self.clients += 1;
                self.refresh_tray();
            }
            Message::Disconnected(connection) => {
                self.clients -= 1;
                self.buckets.remove(&connection);
                let touched = self.scene.disconnect(connection);
                self.publish(&touched);
                self.refresh_tray();
            }
            Message::SetPaused(paused) => self.pause(paused),
            Message::TogglePaused => self.pause(!self.paused),
            Message::SetVisible(visible) => self.show(visible),
            Message::ToggleVisible => self.show(!self.visible),
            Message::ClearAll => self.clear_all(),
            Message::SetDrawing(drawing) => self.draw(drawing),
            Message::ToggleDrawing => self.draw(!self.drawing),
            Message::DrawCreate(display, annotation, reply) => {
                let _ = reply.send(self.draw_create(&display, annotation));
            }
            Message::DrawUndo => {
                let touched = self.scene.undo_user();
                self.publish(&touched);
            }
        }
    }

    fn clear_all(&mut self) {
        if let Ok((_, touched)) = self.scene.clear(&ClearScope::All) {
            self.publish(&touched);
        }
    }

    fn pause(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.draw(false);
            self.clear_all();
        }
        self.refresh_tray();
    }

    fn show(&mut self, visible: bool) {
        if !visible {
            self.draw(false);
        }
        self.visible = visible;
        overlay::set_visible(&self.app, visible);
        self.refresh_tray();
    }

    fn draw(&mut self, drawing: bool) {
        if drawing == self.drawing {
            return;
        }
        if drawing && !self.visible {
            self.show(true);
        }
        self.drawing = drawing;
        overlay::set_interactive(&self.app, drawing);
        for display in &self.scene.topology.displays {
            let _ = self.app.emit_to(overlay::label(&display.id), "draw", drawing);
        }
        self.refresh_tray();
    }

    fn draw_create(&mut self, display: &str, mut annotation: Value) -> Result<()> {
        if let Some(map) = annotation.as_object_mut() {
            map.insert("display_id".into(), json!(display));
        }
        let (_, touched) = self
            .scene
            .create(vec![annotation], USER_SESSION, Some(0), &WriteOptions::default(), false, Instant::now())?;
        self.publish(&touched);
        Ok(())
    }

    fn refresh_tray(&self) {
        tray::refresh(&self.app, self.clients, self.paused, self.visible, self.drawing);
    }

    fn snapshot(&self, display: &str) -> Snapshot {
        Snapshot {
            revision: self.scene.revision,
            animations: self.settings.animations,
            max_fps: self.settings.max_fps,
            stroke_color: self.settings.stroke_color.clone(),
            stroke_width: self.settings.stroke_width,
            font_size: self.settings.font_size,
            annotations: self.scene.snapshot(display, Instant::now()),
        }
    }

    fn publish(&mut self, displays: &Touched) {
        if displays.is_empty() {
            return;
        }
        self.scene.revision += 1;
        for display in displays {
            let _ = self.app.emit_to(overlay::label(display), "scene", self.snapshot(display));
        }
    }

    fn publish_all(&mut self) {
        let all = self.scene.topology.displays.iter().map(|d| d.id.clone()).collect();
        self.publish(&all);
    }

    fn allow(&mut self, connection: u64) -> bool {
        let now = Instant::now();
        let (tokens, last) = self.buckets.entry(connection).or_insert((BURST, now));
        *tokens = (*tokens + now.duration_since(*last).as_secs_f64() * RATE).min(BURST);
        *last = now;
        let ok = *tokens >= 1.0;
        if ok {
            *tokens -= 1.0;
        }
        ok
    }

    fn execute(&mut self, command: Command, origin: Origin, reply: Reply) {
        if !self.allow(origin.connection) {
            let _ = reply.send(Err(OverlayError::new(ErrorCode::RateLimited, "at most 100 commands per second")));
            return;
        }
        let wait = match &command {
            Command::Create { options, .. } | Command::Batch { options, .. } | Command::Update { options, .. } => options.wait_render,
            _ => false,
        };
        match self.commit(command, &origin) {
            Err(e) => {
                let _ = reply.send(Err(e));
            }
            Ok((value, None)) => {
                let _ = reply.send(Ok(value));
            }
            Ok((value, Some(touched))) => {
                self.publish(&touched);
                let value = with(value, "committed", json!(true));
                let value = with(value, "revision", json!(self.scene.revision));
                let value = with(value, "overlay_visible", json!(self.visible));
                if wait && self.visible {
                    self.pending.push(Pending {
                        revision: self.scene.revision,
                        displays: touched,
                        value,
                        reply,
                        deadline: Instant::now() + RENDER_WAIT,
                    });
                } else {
                    let value = if wait { with(value, "rendered", json!(false)) } else { value };
                    let _ = reply.send(Ok(value));
                }
            }
        }
    }

    fn commit(&mut self, command: Command, origin: &Origin) -> Result<(Value, Option<Touched>)> {
        let now = Instant::now();
        if self.paused
            && matches!(
                command,
                Command::Create { .. } | Command::Batch { .. } | Command::Update { .. } | Command::CreateSession { .. }
            )
        {
            return Err(OverlayError::new(
                ErrorCode::Paused,
                "the user paused external drawing, only the user can resume it",
            ));
        }
        match &command {
            Command::Update { id, .. } | Command::Remove { id } => self.scene.reject_user_annotation(id)?,
            Command::Batch { session_id: Some(id), .. }
            | Command::Clear {
                scope: ClearScope::Session(id),
            }
            | Command::CreateSession { session_id: Some(id), .. }
            | Command::EndSession { session_id: id } => reject_user_session(id)?,
            _ => {}
        }
        Ok(match command {
            Command::GetStatus => (self.status(), None),
            Command::GetDisplays => (serde_json::to_value(&self.scene.topology).unwrap_or_default(), None),
            Command::Create { annotation, options } => {
                let (mut created, touched) = self.scene.create(vec![annotation], &origin.session, None, &options, false, now)?;
                (created.remove(0), Some(touched))
            }
            Command::Batch {
                annotations,
                session_id,
                duration_ms,
                options,
            } => {
                let session = session_id.as_deref().unwrap_or(&origin.session);
                let (created, touched) = self.scene.create(annotations, session, duration_ms, &options, true, now)?;
                (json!({ "annotations": created }), Some(touched))
            }
            Command::Update {
                id,
                patch,
                transition_ms,
                options,
            } => {
                let touched = self.scene.update(&id, patch, transition_ms, &options, now)?;
                (json!({ "annotation_id": id }), Some(touched))
            }
            Command::Remove { id } => (json!({ "removed": 1 }), Some(self.scene.remove(&id)?)),
            Command::Clear { scope } => {
                if matches!(scope, ClearScope::All) && !self.settings.allow_external_clear_all {
                    return Err(OverlayError::new(
                        ErrorCode::Forbidden,
                        "clearing all sessions is disabled in settings, clear a session or display instead",
                    ));
                }
                let (removed, touched) = self.scene.clear(&scope)?;
                (json!({ "removed": removed }), Some(touched))
            }
            Command::List { session_id, display_id } => (
                json!({ "annotations": self.scene.list(session_id.as_deref(), display_id.as_deref(), now)? }),
                None,
            ),
            Command::CreateSession {
                session_id,
                bind_to_connection,
            } => {
                let id = self.scene.create_session(session_id, bind_to_connection.then_some(origin.connection), now)?;
                (json!({ "session_id": id }), None)
            }
            Command::EndSession { session_id } => {
                let (removed, touched) = self.scene.end_session(&session_id)?;
                (json!({ "session_id": session_id, "removed": removed }), Some(touched))
            }
        })
    }

    fn status(&self) -> Value {
        json!({
            "running": true,
            "version": env!("CARGO_PKG_VERSION"),
            "protocol_version": PROTOCOL_VERSION,
            "platform": std::env::consts::OS,
            "pid": std::process::id(),
            "paused": self.paused,
            "overlay_visible": self.visible,
            "draw_mode": self.drawing,
            "connected_clients": self.clients,
            "active_annotations": self.scene.len(),
            "active_sessions": self.scene.session_count(),
            "displays": self.scene.topology.displays.len(),
            "topology_revision": self.scene.topology.topology_revision,
            "revision": self.scene.revision,
            "default_duration_ms": self.settings.duration_ms,
            "rest_api": { "enabled": self.settings.rest_enabled, "port": self.settings.rest_port },
        })
    }
}

fn with(mut value: Value, key: &str, v: Value) -> Value {
    value[key] = v;
    value
}

use crate::*;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const USER_SESSION: &str = "user";
const SESSION_IDLE: Duration = Duration::from_secs(1800);

struct Entry {
    id: String,
    session: String,
    source: AnnotationSpec,
    resolved: AnnotationSpec,
    created: Instant,
    created_at: u64,
    expires: Option<Instant>,
    transition_ms: u64,
    version: u64,
}

struct Session {
    last_used: Instant,
    connection: Option<u64>,
}

pub struct Scene {
    entries: Vec<Entry>,
    sessions: HashMap<String, Session>,
    pub topology: Topology,
    pub revision: u64,
    pub default_duration_ms: u64,
    next_id: u64,
}

pub type Touched = BTreeSet<String>;

fn user_owned() -> OverlayError {
    OverlayError::new(
        ErrorCode::Forbidden,
        "session 'user' holds what the user drew by hand, only the user can change it",
    )
}

pub fn reject_user_session(session: &str) -> Result<()> {
    if session == USER_SESSION { Err(user_owned()) } else { Ok(()) }
}

fn merge(target: &mut Value, patch: Value) {
    match (target, patch) {
        (Value::Object(t), Value::Object(p)) => {
            for (k, v) in p {
                if v.is_null() {
                    t.remove(&k);
                } else if v.is_object() && t.get(&k).is_some_and(Value::is_object) {
                    merge(&mut t[&k], v);
                } else {
                    t.insert(k, v);
                }
            }
        }
        (t, p) => *t = p,
    }
}

impl Scene {
    pub fn new(topology: Topology, default_duration_ms: u64) -> Self {
        Self {
            entries: vec![],
            sessions: HashMap::new(),
            topology,
            revision: 0,
            default_duration_ms,
            next_id: 1,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    fn expiry(&self, duration_ms: Option<u64>, now: Instant) -> Option<Instant> {
        match duration_ms.unwrap_or(self.default_duration_ms) {
            0 => None,
            ms => Some(now + Duration::from_millis(ms)),
        }
    }

    fn touch(&mut self, id: &str, now: Instant) {
        self.sessions
            .entry(id.into())
            .or_insert(Session {
                last_used: now,
                connection: None,
            })
            .last_used = now;
    }

    fn check_topology(&self, options: &WriteOptions) -> Result<()> {
        match options.topology_revision {
            Some(r) if r != self.topology.topology_revision => Err(OverlayError::new(
                ErrorCode::StaleTopology,
                format!("topology_revision is {}, call get_displays again", self.topology.topology_revision),
            )),
            _ => Ok(()),
        }
    }

    pub fn create(
        &mut self,
        values: Vec<Value>,
        session: &str,
        duration_ms: Option<u64>,
        options: &WriteOptions,
        batch: bool,
        now: Instant,
    ) -> Result<(Vec<Value>, Touched)> {
        self.check_topology(options)?;
        if values.is_empty() {
            return Err(OverlayError::invalid("annotations", "must not be empty"));
        }
        if values.len() > validate::MAX_BATCH {
            return Err(OverlayError::new(
                ErrorCode::LimitExceeded,
                format!("at most {} annotations per batch", validate::MAX_BATCH),
            ));
        }
        if self.entries.len() + values.len() > validate::MAX_ANNOTATIONS {
            return Err(OverlayError::new(
                ErrorCode::LimitExceeded,
                format!("at most {} active annotations", validate::MAX_ANNOTATIONS),
            ));
        }
        let mut ready = Vec::with_capacity(values.len());
        for (i, value) in values.into_iter().enumerate() {
            let item = || -> Result<_> {
                let mut source = parse_spec(value)?;
                source.duration_ms = source.duration_ms.or(duration_ms);
                source.session_id.get_or_insert_with(|| session.into());
                if session != USER_SESSION && source.session_id.as_deref() == Some(USER_SESSION) {
                    return Err(user_owned());
                }
                validate::spec(&mut source)?;
                let resolved = resolve(&source, &self.topology)?;
                source.display_id = resolved.display_id.clone();
                Ok((source, resolved))
            };
            ready.push(item().map_err(|e| OverlayError {
                index: batch.then_some(i),
                ..e
            })?);
        }
        let new_sessions: BTreeSet<&String> = ready
            .iter()
            .filter_map(|(s, _)| s.session_id.as_ref())
            .filter(|s| !self.sessions.contains_key(*s))
            .collect();
        if self.sessions.len() + new_sessions.len() > validate::MAX_SESSIONS {
            return Err(OverlayError::new(
                ErrorCode::LimitExceeded,
                format!("at most {} sessions", validate::MAX_SESSIONS),
            ));
        }
        let created_at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let mut out = vec![];
        let mut touched = Touched::new();
        for (source, resolved) in ready {
            let id = format!("ann_{}", self.next_id);
            self.next_id += 1;
            let session = source.session_id.clone().unwrap_or_else(|| session.into());
            self.touch(&session, now);
            touched.insert(resolved.display_id.clone());
            out.push(json!({
                "annotation_id": id,
                "session_id": session,
                "display_id": resolved.display_id,
                "duration_ms": source.duration_ms.unwrap_or(self.default_duration_ms),
            }));
            let expires = self.expiry(source.duration_ms, now);
            self.entries.push(Entry {
                id,
                session,
                source,
                resolved,
                created: now,
                created_at,
                expires,
                transition_ms: 0,
                version: 0,
            });
        }
        Ok((out, touched))
    }

    pub fn update(&mut self, id: &str, patch: Value, transition_ms: u64, options: &WriteOptions, now: Instant) -> Result<Touched> {
        self.check_topology(options)?;
        let index = self.index(id)?;
        if !patch.is_object() {
            return Err(OverlayError::invalid("patch", "must be an object"));
        }
        for key in ["session_id", "type"] {
            if patch.get(key).is_some() {
                return Err(OverlayError::invalid(key, format!("'{key}' cannot be changed")));
            }
        }
        if transition_ms > 60_000 {
            return Err(OverlayError::invalid("transition_ms", "at most 60000"));
        }
        let new_duration = patch.get("duration_ms").is_some();
        let mut value = serde_json::to_value(&self.entries[index].source).map_err(|e| OverlayError::invalid("patch", e.to_string()))?;
        merge(&mut value, patch);
        let mut source = parse_spec(value)?;
        validate::spec(&mut source)?;
        let resolved = resolve(&source, &self.topology)?;
        source.display_id = resolved.display_id.clone();
        let expires = new_duration.then(|| self.expiry(source.duration_ms, now));
        let entry = &mut self.entries[index];
        let mut touched = Touched::from([entry.resolved.display_id.clone()]);
        touched.insert(resolved.display_id.clone());
        entry.source = source;
        entry.resolved = resolved;
        entry.transition_ms = transition_ms;
        entry.version += 1;
        if let Some(expires) = expires {
            entry.expires = expires;
        }
        let session = entry.session.clone();
        self.touch(&session, now);
        Ok(touched)
    }

    fn index(&self, id: &str) -> Result<usize> {
        self.entries
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| OverlayError::new(ErrorCode::NotFound, format!("annotation '{id}' does not exist or has expired")))
    }

    fn remove_where(&mut self, f: impl Fn(&Entry) -> bool) -> (usize, Touched) {
        let before = self.entries.len();
        let mut touched = Touched::new();
        self.entries.retain(|e| {
            let gone = f(e);
            if gone {
                touched.insert(e.resolved.display_id.clone());
            }
            !gone
        });
        (before - self.entries.len(), touched)
    }

    pub fn reject_user_annotation(&self, id: &str) -> Result<()> {
        reject_user_session(&self.entries[self.index(id)?].session)
    }

    pub fn undo_user(&mut self) -> Touched {
        let last = self.entries.iter().rfind(|e| e.session == USER_SESSION).map(|e| e.id.clone());
        last.map(|id| self.remove_where(|e| e.id == id).1).unwrap_or_default()
    }

    pub fn remove(&mut self, id: &str) -> Result<Touched> {
        self.index(id)?;
        Ok(self.remove_where(|e| e.id == id).1)
    }

    pub fn clear(&mut self, scope: &ClearScope) -> Result<(usize, Touched)> {
        Ok(match scope {
            ClearScope::All => self.remove_where(|_| true),
            ClearScope::Session(s) => self.remove_where(|e| e.session == *s),
            ClearScope::Display(d) => {
                let id = self.topology.find(d)?.id.clone();
                self.remove_where(|e| e.resolved.display_id == id && e.session != USER_SESSION)
            }
        })
    }

    pub fn list(&self, session: Option<&str>, display: Option<&str>, now: Instant) -> Result<Vec<Value>> {
        let display = display.map(|d| self.topology.find(d).map(|d| d.id.clone())).transpose()?;
        Ok(self
            .entries
            .iter()
            .filter(|e| session.is_none_or(|s| e.session == s) && display.as_ref().is_none_or(|d| e.resolved.display_id == *d))
            .map(|e| {
                let mut v = serde_json::to_value(&e.resolved).unwrap_or_default();
                v["annotation_id"] = json!(e.id);
                v["created_at"] = json!(e.created_at);
                v["expires_in_ms"] = json!(e.expires.map(|x| x.saturating_duration_since(now).as_millis() as u64));
                v
            })
            .collect())
    }

    pub fn create_session(&mut self, id: Option<String>, connection: Option<u64>, now: Instant) -> Result<String> {
        let id = match id {
            Some(id) => id,
            None => {
                self.next_id += 1;
                format!("session-{}", self.next_id)
            }
        };
        validate::session_id(&id)?;
        if !self.sessions.contains_key(&id) && self.sessions.len() >= validate::MAX_SESSIONS {
            return Err(OverlayError::new(
                ErrorCode::LimitExceeded,
                format!("at most {} sessions", validate::MAX_SESSIONS),
            ));
        }
        self.touch(&id, now);
        if let (Some(s), Some(c)) = (self.sessions.get_mut(&id), connection) {
            s.connection = Some(c);
        }
        Ok(id)
    }

    pub fn end_session(&mut self, id: &str) -> Result<(usize, Touched)> {
        self.sessions
            .remove(id)
            .ok_or_else(|| OverlayError::new(ErrorCode::NotFound, format!("session '{id}' does not exist")))?;
        Ok(self.remove_where(|e| e.session == id))
    }

    pub fn disconnect(&mut self, connection: u64) -> Touched {
        self.end_sessions(|_, s| s.connection == Some(connection))
    }

    fn end_sessions(&mut self, f: impl Fn(&str, &Session) -> bool) -> Touched {
        let gone: Vec<String> = self.sessions.iter().filter(|(k, s)| f(k, s)).map(|(k, _)| k.clone()).collect();
        gone.iter().flat_map(|id| self.end_session(id).map(|r| r.1).unwrap_or_default()).collect()
    }

    pub fn expire(&mut self, now: Instant) -> Touched {
        let mut touched = self.remove_where(|e| e.expires.is_some_and(|x| x <= now)).1;
        touched.extend(self.end_sessions(|id, s| id != USER_SESSION && s.connection.is_none() && s.last_used + SESSION_IDLE <= now));
        touched
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        let entries = self.entries.iter().filter_map(|e| e.expires);
        let sessions = self
            .sessions
            .iter()
            .filter(|(id, s)| *id != USER_SESSION && s.connection.is_none())
            .map(|(_, s)| s.last_used + SESSION_IDLE);
        entries.chain(sessions).min()
    }

    pub fn set_topology(&mut self, mut next: Topology) -> bool {
        next.topology_revision = self.topology.topology_revision;
        if next == self.topology {
            return false;
        }
        next.topology_revision += 1;
        let old = std::mem::replace(&mut self.topology, next);
        let topology = &self.topology;
        self.entries.retain_mut(|e| {
            let Ok(now) = topology.find(&e.resolved.display_id) else { return false };
            let same = old
                .find(&e.resolved.display_id)
                .is_ok_and(|was| was.logical_size == now.logical_size && was.physical_size == now.physical_size && was.scale_factor == now.scale_factor);
            if same {
                return true;
            }
            if has_geometry(&e.source) && e.source.coordinate_space != CoordinateSpace::Normalized {
                return false;
            }
            resolve(&e.source, topology).map(|r| e.resolved = r).is_ok()
        });
        true
    }

    pub fn snapshot(&self, display: &str, now: Instant) -> Vec<Annotation> {
        let mut out: Vec<Annotation> = self
            .entries
            .iter()
            .filter(|e| e.resolved.display_id == display)
            .map(|e| Annotation {
                id: e.id.clone(),
                created_at: e.created_at,
                age_ms: now.saturating_duration_since(e.created).as_millis() as u64,
                transition_ms: e.transition_ms,
                version: e.version,
                spec: AnnotationSpec {
                    duration_ms: Some(e.source.duration_ms.unwrap_or(self.default_duration_ms)),
                    ..e.resolved.clone()
                },
            })
            .collect();
        out.sort_by_key(|a| a.spec.z_index);
        out
    }
}

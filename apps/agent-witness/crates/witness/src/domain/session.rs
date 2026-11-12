//! Agent session life cycle: Started -> Stopped, nothing else.
use super::{AgentAction, UtcSeconds};

/// State of an agent session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Started,
    Stopped,
}

/// Why a session operation was rejected. A rejected operation changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// An action was recorded after the session stopped.
    SessionStopped,
    /// The session was already stopped.
    AlreadyStopped,
}

/// One run of an AI agent and the actions recorded in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    started_at: UtcSeconds,
    stopped_at: Option<UtcSeconds>,
    actions: Vec<AgentAction>,
}

impl AgentSession {
    pub fn start(at: UtcSeconds) -> Self {
        Self {
            started_at: at,
            stopped_at: None,
            actions: Vec::new(),
        }
    }

    pub fn state(&self) -> SessionState {
        if self.stopped_at.is_some() {
            SessionState::Stopped
        } else {
            SessionState::Started
        }
    }

    pub fn started_at(&self) -> &UtcSeconds {
        &self.started_at
    }

    pub fn record(&mut self, action: AgentAction) -> Result<(), SessionError> {
        if self.state() == SessionState::Stopped {
            return Err(SessionError::SessionStopped);
        }
        self.actions.push(action);
        Ok(())
    }

    pub fn stop(&mut self, at: UtcSeconds) -> Result<(), SessionError> {
        if self.state() == SessionState::Stopped {
            return Err(SessionError::AlreadyStopped);
        }
        self.stopped_at = Some(at);
        Ok(())
    }

    pub fn actions(&self) -> &[AgentAction] {
        &self.actions
    }
}

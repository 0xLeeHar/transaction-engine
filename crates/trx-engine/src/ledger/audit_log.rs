use crate::ledger::hash::LogHash;
use crate::ledger::log_envelope::{LogEntry, LogEnvelope};

pub struct AuditLog {
    log: Vec<LogEnvelope>,
    last_hash: Option<LogHash>,
}

impl Default for AuditLog {
    fn default() -> Self {
        AuditLog {
            log: Vec::new(),
            last_hash: None,
        }
    }
}

impl AuditLog {
    /// Starts a log whose first entry is chained onto `seed`, a hash from another log
    pub(super) fn with_seed(seed: LogHash) -> Self {
        AuditLog {
            log: Vec::new(),
            last_hash: Some(seed),
        }
    }

    /// Appends `entry` and returns its chain hash
    pub(super) fn append_log(&mut self, entry: LogEntry) -> LogHash {
        let env = LogEnvelope::new(entry, self.last_hash);

        let hash = env.hash();

        self.last_hash = Some(hash);
        self.log.push(env);

        hash
    }
}

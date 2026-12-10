//! Offline-only, synthetic development core. No network or provider access.
#![forbid(unsafe_code)]
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub account: String,
    pub collection: String,
    pub epoch: String,
}
impl Scope {
    fn valid(&self) -> bool {
        [&self.account, &self.collection, &self.epoch]
            .iter()
            .all(|s| valid_id(s))
    }
}
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub body: Vec<u8>,
    pub etag: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Upload {
        body: Vec<u8>,
        if_match: Option<String>,
    },
    Download(Vec<u8>),
    DeleteRemote {
        if_match: String,
    },
    DeleteLocal,
    Conflict {
        base: Option<Vec<u8>>,
        local: Option<Vec<u8>>,
        remote: Option<Vec<u8>>,
    },
}
#[derive(Debug, PartialEq, Eq)]
pub enum Block {
    InvalidScope,
    Incomplete,
    InvalidRecord,
    Limit,
    DeletionSpike,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub actions: BTreeMap<String, Action>,
    pub destructive: usize,
    pub requires_review: bool,
}
#[derive(Debug)]
pub struct Snapshot<T> {
    pub scope: Scope,
    pub complete: bool,
    pub records: BTreeMap<String, T>,
}
const MAX_RECORDS: usize = 10_000;
const MAX_BODY: usize = 1024 * 1024;
const MAX_TOTAL: usize = 32 * 1024 * 1024;
fn strong_etag(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 2
        && b.len() <= 512
        && b[0] == b'"'
        && b[b.len() - 1] == b'"'
        && b[1..b.len() - 1]
            .iter()
            .all(|&c| c == 0x21 || (0x23..=0x7e).contains(&c))
}
pub fn reconcile(
    base: &Snapshot<Vec<u8>>,
    local: &Snapshot<Vec<u8>>,
    remote: &Snapshot<Remote>,
) -> Result<Plan, Block> {
    if !base.scope.valid() || base.scope != local.scope || base.scope != remote.scope {
        return Err(Block::InvalidScope);
    }
    if !base.complete || !local.complete || !remote.complete {
        return Err(Block::Incomplete);
    }
    if [
        base.records.len(),
        local.records.len(),
        remote.records.len(),
    ]
    .iter()
    .any(|&n| n > MAX_RECORDS)
    {
        return Err(Block::Limit);
    }
    let mut total = 0usize;
    for (k, v) in base.records.iter().chain(&local.records) {
        if !valid_id(k) || v.len() > MAX_BODY {
            return Err(Block::InvalidRecord);
        }
        total = total.saturating_add(v.len());
    }
    for (k, v) in &remote.records {
        if !valid_id(k) || v.body.len() > MAX_BODY || !strong_etag(&v.etag) {
            return Err(Block::InvalidRecord);
        }
        total = total.saturating_add(v.body.len());
    }
    if total > MAX_TOTAL {
        return Err(Block::Limit);
    }
    let keys: BTreeSet<_> = base
        .records
        .keys()
        .chain(local.records.keys())
        .chain(remote.records.keys())
        .collect();
    if keys.len() > MAX_RECORDS {
        return Err(Block::Limit);
    }
    let mut actions = BTreeMap::new();
    let mut destructive = 0;
    for k in keys {
        let b = base.records.get(k);
        let l = local.records.get(k);
        let rr = remote.records.get(k);
        let r = rr.map(|v| &v.body);
        if l == r {
            continue;
        }
        let a = if r == b {
            match l {
                Some(body) => Action::Upload {
                    body: body.clone(),
                    if_match: rr.map(|v| v.etag.clone()),
                },
                None => {
                    destructive += 1;
                    Action::DeleteRemote {
                        if_match: rr.expect("remote differs from absent local").etag.clone(),
                    }
                }
            }
        } else if l == b {
            match r {
                Some(body) => Action::Download(body.clone()),
                None => {
                    destructive += 1;
                    Action::DeleteLocal
                }
            }
        } else {
            Action::Conflict {
                base: b.cloned(),
                local: l.cloned(),
                remote: r.cloned(),
            }
        };
        actions.insert(k.clone(), a);
    }
    // A single deletion is already a review item. A batch spike blocks the entire plan.
    if destructive >= 10 || (destructive >= 2 && destructive * 100 >= base.records.len() * 20) {
        return Err(Block::DeletionSpike);
    }
    let requires_review = destructive > 0
        || actions
            .values()
            .any(|a| matches!(a, Action::Conflict { .. }));
    Ok(Plan {
        actions,
        destructive,
        requires_review,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Prepared,
    Uncertain,
    Verified,
}
impl State {
    fn label(self) -> &'static str {
        match self {
            Self::Prepared => "prepared",
            Self::Uncertain => "uncertain",
            Self::Verified => "verified",
        }
    }
    fn parse(s: &str) -> Result<Self, JournalError> {
        match s {
            "prepared" => Ok(Self::Prepared),
            "uncertain" => Ok(Self::Uncertain),
            "verified" => Ok(Self::Verified),
            _ => Err(JournalError::Invalid),
        }
    }
}
#[derive(Debug)]
pub enum JournalError {
    Invalid,
    Collision,
    WrongState,
    Sql(rusqlite::Error),
}
impl From<rusqlite::Error> for JournalError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub scope: Scope,
    pub id: String,
    pub resource: String,
    pub payload: Vec<u8>,
    pub state: State,
}
/// SQLite development journal; synthetic data only. Not encrypted, no live dispatcher.
/// Caller owns the connection/path. Schema refuses unknown version/identity.
pub struct Journal {
    db: Connection,
}
const APP_ID: i64 = 0x44415643;
impl Journal {
    pub fn open(mut db: Connection) -> Result<Self, JournalError> {
        db.busy_timeout(std::time::Duration::from_secs(2))?;
        db.pragma_update(None, "synchronous", "FULL")?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let app: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
        let ver: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if app == 0 && ver == 0 {
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )?;
            if count != 0 {
                return Err(JournalError::Invalid);
            }
            tx.execute_batch("CREATE TABLE journal(account TEXT NOT NULL, collection TEXT NOT NULL, epoch TEXT NOT NULL, id TEXT NOT NULL, resource TEXT NOT NULL, payload BLOB NOT NULL CHECK(length(payload)<=1048576), state TEXT NOT NULL CHECK(state IN ('prepared','uncertain','verified')), PRIMARY KEY(account,collection,epoch,id)) STRICT;")?;
            tx.pragma_update(None, "application_id", APP_ID)?;
            tx.pragma_update(None, "user_version", 1)?;
        } else if app != APP_ID || ver != 1 {
            return Err(JournalError::Invalid);
        }
        tx.commit()?;
        // Fail closed on missing schema/columns.
        db.prepare(
            "SELECT account,collection,epoch,id,resource,payload,state FROM journal LIMIT 0",
        )?;
        Ok(Self { db })
    }
    pub fn prepare(
        &mut self,
        scope: &Scope,
        id: &str,
        resource: &str,
        payload: &[u8],
    ) -> Result<State, JournalError> {
        if !scope.valid() || !valid_id(id) || !valid_id(resource) || payload.len() > MAX_BODY {
            return Err(JournalError::Invalid);
        }
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let row:Option<(String,Vec<u8>,String)>=tx.query_row("SELECT resource,payload,state FROM journal WHERE account=?1 AND collection=?2 AND epoch=?3 AND id=?4",params![scope.account,scope.collection,scope.epoch,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
        let state = if let Some((res, body, state)) = row {
            if res != resource || body != payload {
                return Err(JournalError::Collision);
            }
            State::parse(&state)?
        } else {
            let (count, bytes): (i64, i64) = tx.query_row(
                "SELECT count(*),coalesce(sum(length(payload)),0) FROM journal",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if count >= MAX_RECORDS as i64 || bytes + payload.len() as i64 > MAX_TOTAL as i64 {
                return Err(JournalError::Invalid);
            }
            tx.execute(
                "INSERT INTO journal VALUES(?1,?2,?3,?4,?5,?6,'prepared')",
                params![
                    scope.account,
                    scope.collection,
                    scope.epoch,
                    id,
                    resource,
                    payload
                ],
            )?;
            State::Prepared
        };
        tx.commit()?;
        Ok(state)
    }
    /// Prepared -> uncertain before a potential dispatch. Uncertain -> verified
    /// only after caller-provided verification. No reset/retry path.
    pub fn transition(
        &mut self,
        scope: &Scope,
        id: &str,
        from: State,
        to: State,
    ) -> Result<(), JournalError> {
        if !scope.valid()
            || !valid_id(id)
            || !matches!(
                (from, to),
                (State::Prepared, State::Uncertain) | (State::Uncertain, State::Verified)
            )
        {
            return Err(JournalError::Invalid);
        }
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let n=tx.execute("UPDATE journal SET state=?1 WHERE account=?2 AND collection=?3 AND epoch=?4 AND id=?5 AND state=?6",params![to.label(),scope.account,scope.collection,scope.epoch,id,from.label()])?;
        if n != 1 {
            return Err(JournalError::WrongState);
        }
        tx.commit()?;
        Ok(())
    }
    pub fn entries(&self, scope: &Scope) -> Result<Vec<Entry>, JournalError> {
        if !scope.valid() {
            return Err(JournalError::Invalid);
        }
        let mut stmt=self.db.prepare("SELECT id,resource,payload,state FROM journal WHERE account=?1 AND collection=?2 AND epoch=?3 ORDER BY id")?;
        let rows = stmt.query_map(params![scope.account, scope.collection, scope.epoch], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|r| {
            let (id, resource, payload, state) = r?;
            Ok(Entry {
                scope: scope.clone(),
                id,
                resource,
                payload,
                state: State::parse(&state)?,
            })
        })
        .collect()
    }
}

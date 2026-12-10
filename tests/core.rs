use dav_connect::*;
use rusqlite::Connection;
fn scope() -> Scope {
    Scope {
        account: "a".into(),
        collection: "c".into(),
        epoch: "e".into(),
    }
}
fn snap(values: &[(&str, &str)]) -> Snapshot<Vec<u8>> {
    Snapshot {
        scope: scope(),
        complete: true,
        records: values
            .iter()
            .map(|(k, v)| (k.to_string(), v.as_bytes().to_vec()))
            .collect(),
    }
}
fn remote(values: &[(&str, &str)]) -> Snapshot<Remote> {
    Snapshot {
        scope: scope(),
        complete: true,
        records: values
            .iter()
            .map(|(k, v)| {
                (
                    k.to_string(),
                    Remote {
                        body: v.as_bytes().to_vec(),
                        etag: "\"v1\"".into(),
                    },
                )
            })
            .collect(),
    }
}
#[test]
fn unchanged() {
    assert!(
        reconcile(
            &snap(&[("x", "a")]),
            &snap(&[("x", "a")]),
            &remote(&[("x", "a")])
        )
        .unwrap()
        .actions
        .is_empty()
    );
}
#[test]
fn create_precondition() {
    let p = reconcile(&snap(&[]), &snap(&[("x", "a")]), &remote(&[])).unwrap();
    assert_eq!(
        p.actions["x"],
        Action::Upload {
            body: b"a".to_vec(),
            if_match: None
        }
    );
}
#[test]
fn conditional_update() {
    let p = reconcile(
        &snap(&[("x", "a")]),
        &snap(&[("x", "b")]),
        &remote(&[("x", "a")]),
    )
    .unwrap();
    assert_eq!(
        p.actions["x"],
        Action::Upload {
            body: b"b".to_vec(),
            if_match: Some("\"v1\"".into())
        }
    );
}
#[test]
fn pull() {
    let p = reconcile(
        &snap(&[("x", "a")]),
        &snap(&[("x", "a")]),
        &remote(&[("x", "b")]),
    )
    .unwrap();
    assert_eq!(p.actions["x"], Action::Download(b"b".to_vec()));
}
#[test]
fn conflict_retains_all() {
    let p = reconcile(
        &snap(&[("x", "a")]),
        &snap(&[("x", "b")]),
        &remote(&[("x", "c")]),
    )
    .unwrap();
    assert!(p.requires_review);
    assert_eq!(
        p.actions["x"],
        Action::Conflict {
            base: Some(b"a".to_vec()),
            local: Some(b"b".to_vec()),
            remote: Some(b"c".to_vec())
        }
    );
}
#[test]
fn edit_delete_conflict() {
    let p = reconcile(&snap(&[("x", "a")]), &snap(&[("x", "b")]), &remote(&[])).unwrap();
    assert!(matches!(
        p.actions["x"],
        Action::Conflict { remote: None, .. }
    ));
}
#[test]
fn local_deletion_review() {
    let p = reconcile(&snap(&[("x", "a")]), &snap(&[("x", "a")]), &remote(&[])).unwrap();
    assert_eq!(p.actions["x"], Action::DeleteLocal);
    assert!(p.requires_review);
}
#[test]
fn remote_deletion_review() {
    let p = reconcile(&snap(&[("x", "a")]), &snap(&[]), &remote(&[("x", "a")])).unwrap();
    assert_eq!(
        p.actions["x"],
        Action::DeleteRemote {
            if_match: "\"v1\"".into()
        }
    );
    assert!(p.requires_review);
}
#[test]
fn partial_never_deletes() {
    let mut r = remote(&[]);
    r.complete = false;
    assert_eq!(
        reconcile(&snap(&[("x", "a")]), &snap(&[("x", "a")]), &r),
        Err(Block::Incomplete)
    );
}
#[test]
fn wrong_epoch() {
    let mut r = remote(&[]);
    r.scope.epoch = "other".into();
    assert_eq!(
        reconcile(&snap(&[]), &snap(&[]), &r),
        Err(Block::InvalidScope)
    );
}
#[test]
fn wrong_account() {
    let mut l = snap(&[]);
    l.scope.account = "b".into();
    assert_eq!(
        reconcile(&snap(&[]), &l, &remote(&[])),
        Err(Block::InvalidScope)
    );
}
#[test]
fn weak_etag_rejected() {
    let mut r = remote(&[("x", "a")]);
    r.records.get_mut("x").unwrap().etag = "W/\"v1\"".into();
    assert_eq!(
        reconcile(&snap(&[]), &snap(&[]), &r),
        Err(Block::InvalidRecord)
    );
}
#[test]
fn invalid_id() {
    assert_eq!(
        reconcile(&snap(&[]), &snap(&[("../x", "a")]), &remote(&[])),
        Err(Block::InvalidRecord)
    );
}
#[test]
fn mass_delete() {
    let b = snap(&[("x", "a"), ("y", "a")]);
    assert_eq!(reconcile(&b, &b, &remote(&[])), Err(Block::DeletionSpike));
}
#[test]
fn identical_concurrent_create() {
    assert!(
        reconcile(&snap(&[]), &snap(&[("x", "a")]), &remote(&[("x", "a")]))
            .unwrap()
            .actions
            .is_empty()
    );
}
#[test]
fn journal_idempotent() {
    let mut j = Journal::open(Connection::open_in_memory().unwrap()).unwrap();
    assert_eq!(
        j.prepare(&scope(), "op", "r", b"a").unwrap(),
        State::Prepared
    );
    assert_eq!(
        j.prepare(&scope(), "op", "r", b"a").unwrap(),
        State::Prepared
    );
    assert!(matches!(
        j.prepare(&scope(), "op", "r", b"b"),
        Err(JournalError::Collision)
    ));
    assert_eq!(j.entries(&scope()).unwrap().len(), 1);
}
#[test]
fn journal_isolation() {
    let mut j = Journal::open(Connection::open_in_memory().unwrap()).unwrap();
    let mut other = scope();
    other.epoch = "other".into();
    j.prepare(&scope(), "op", "r", b"a").unwrap();
    assert!(j.entries(&other).unwrap().is_empty());
    assert!(matches!(
        j.transition(&other, "op", State::Prepared, State::Uncertain),
        Err(JournalError::WrongState)
    ));
}
#[test]
fn journal_transitions() {
    let mut j = Journal::open(Connection::open_in_memory().unwrap()).unwrap();
    j.prepare(&scope(), "op", "r", b"a").unwrap();
    assert!(
        j.transition(&scope(), "op", State::Prepared, State::Verified)
            .is_err()
    );
    j.transition(&scope(), "op", State::Prepared, State::Uncertain)
        .unwrap();
    assert_eq!(
        j.prepare(&scope(), "op", "r", b"a").unwrap(),
        State::Uncertain
    );
    assert!(
        j.transition(&scope(), "op", State::Uncertain, State::Prepared)
            .is_err()
    );
    j.transition(&scope(), "op", State::Uncertain, State::Verified)
        .unwrap();
    assert_eq!(j.entries(&scope()).unwrap()[0].state, State::Verified);
}
#[test]
fn refuses_foreign_db() {
    let db = Connection::open_in_memory().unwrap();
    db.execute("CREATE TABLE unrelated(x)", []).unwrap();
    assert!(matches!(Journal::open(db), Err(JournalError::Invalid)));
}
#[test]
fn persistent_reopen_and_stale_writer() {
    let dir = std::env::temp_dir().join(format!(
        "dav-connect-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("journal.sqlite");
    {
        let mut j = Journal::open(Connection::open(&path).unwrap()).unwrap();
        j.prepare(&scope(), "op", "r", b"synthetic").unwrap();
        j.transition(&scope(), "op", State::Prepared, State::Uncertain)
            .unwrap();
    }
    {
        let mut j = Journal::open(Connection::open(&path).unwrap()).unwrap();
        let mut other = Journal::open(Connection::open(&path).unwrap()).unwrap();
        assert_eq!(j.entries(&scope()).unwrap()[0].payload, b"synthetic");
        assert_eq!(j.entries(&scope()).unwrap()[0].state, State::Uncertain);
        j.transition(&scope(), "op", State::Uncertain, State::Verified)
            .unwrap();
        assert!(matches!(
            other.transition(&scope(), "op", State::Uncertain, State::Verified),
            Err(JournalError::WrongState)
        ));
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn journal_crash_child() {
    let Some(path) = std::env::var_os("DAV_CONNECT_SYNTHETIC_CRASH_FIXTURE") else {
        return;
    };
    let mut j = Journal::open(Connection::open(path).unwrap()).unwrap();
    j.prepare(&scope(), "crash-op", "r", b"synthetic crash record")
        .unwrap();
    j.transition(&scope(), "crash-op", State::Prepared, State::Uncertain)
        .unwrap();
    std::process::exit(73);
}

#[test]
fn journal_survives_abrupt_exit() {
    use std::os::unix::fs::DirBuilderExt;
    let dir = std::env::temp_dir().join(format!(
        "dav-connect-crash-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let path = dir.join("fixture.sqlite");
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "journal_crash_child"])
        .env("DAV_CONNECT_SYNTHETIC_CRASH_FIXTURE", &path)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(73));
    {
        let j = Journal::open(Connection::open(&path).unwrap()).unwrap();
        let entries = j.entries(&scope()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].state, State::Uncertain);
        assert_eq!(entries[0].payload, b"synthetic crash record");
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn rejects_oversized_record() {
    let mut local = snap(&[]);
    local
        .records
        .insert("large".into(), vec![0; 1024 * 1024 + 1]);
    assert_eq!(
        reconcile(&snap(&[]), &local, &remote(&[])),
        Err(Block::InvalidRecord)
    );
}

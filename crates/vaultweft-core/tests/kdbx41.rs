//! Regression tests using the upstream KeePassXC-generated KDBX 4.1 fixture.
#![forbid(unsafe_code)]
#![allow(clippy::expect_used)]

use keepass::{DatabaseKey, config::DatabaseVersion, db::Database};
use vaultweft_core::parse_database;

const FIXTURE: &[u8] = include_bytes!("fixtures/test_db_kdbx41_features.kdbx");
const KDBX3_FIXTURE: &[u8] = include_bytes!("fixtures/test_db_with_password.kdbx");
const PASSWORD: &str = "demopass";

fn fixture_key() -> DatabaseKey {
    DatabaseKey::new().with_password(PASSWORD)
}

#[test]
fn opens_real_kdbx41_fixture_and_reports_exact_version() {
    let db = parse_database(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");
    assert_eq!(db.config.version, DatabaseVersion::KDB4(1));
    assert!(
        !db.root().name.is_empty(),
        "KeePassXC fixture should contain a named root group"
    );
}

#[test]
fn kdbx41_fixture_survives_two_save_reopen_cycles_without_model_loss() {
    let original = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");

    let mut first_save = Vec::new();
    original
        .save(&mut first_save, fixture_key())
        .expect("save KDBX 4.1");
    let first_reopen = Database::parse(&first_save, fixture_key()).expect("reopen first save");
    assert_eq!(
        first_reopen, original,
        "first round trip changed the database model"
    );
    assert_eq!(first_reopen.config.version, DatabaseVersion::KDB4(1));

    let mut second_save = Vec::new();
    first_reopen
        .save(&mut second_save, fixture_key())
        .expect("save second generation");
    let second_reopen = Database::parse(&second_save, fixture_key()).expect("reopen second save");
    assert_eq!(
        second_reopen, first_reopen,
        "second round trip changed the database model"
    );
}

#[test]
fn kdbx41_writer_emits_kc_compatible_nullable_fields() {
    let db = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");
    let mut output = Vec::new();
    db.save(&mut output, fixture_key()).expect("save KDBX 4.1");
    let xml = Database::get_xml(&mut output.as_slice(), fixture_key()).expect("extract XML");
    let xml = String::from_utf8(xml).expect("KDBX XML is UTF-8");

    assert!(xml.contains("<EnableSearching>null</EnableSearching>"));
    assert!(xml.contains("<EnableAutoType>null</EnableAutoType>"));
    assert!(xml.contains("<DataTransferObfuscation>0</DataTransferObfuscation>"));
}

#[test]
fn keepassxc_cli_opens_vaultweft_written_kdbx41() {
    use std::{
        io::Write as _,
        process::{Command, Stdio},
        time::{SystemTime, UNIX_EPOCH},
    };

    let db = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");
    let mut output = Vec::new();
    db.save(&mut output, fixture_key())
        .expect("write KDBX 4.1 fixture");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "vaultweft-kdbx41-{}-{nonce}.kdbx",
        std::process::id()
    ));
    std::fs::write(&path, &output).expect("write temporary KDBX fixture");

    let spawned = Command::new("keepassxc-cli")
        .arg("ls")
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    let mut child = match spawned {
        Ok(child) => child,
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && std::env::var_os("VAULTWEFT_REQUIRE_KEEPASSXC").is_none() =>
        {
            let _ = std::fs::remove_file(&path);
            return;
        }
        Err(error) => {
            let _ = std::fs::remove_file(&path);
            panic!("could not launch keepassxc-cli: {error}");
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{PASSWORD}").expect("send fixture password to KeePassXC");
    }
    let result = child.wait_with_output();
    let _ = std::fs::remove_file(&path);
    let result = result.expect("wait for KeePassXC CLI");

    assert!(
        result.status.success(),
        "KeePassXC rejected Vaultweft KDBX 4.1 output: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        !String::from_utf8_lossy(&result.stdout).trim().is_empty(),
        "KeePassXC opened the file but listed no entries"
    );
}

#[test]
fn opens_real_kdbx3_fixture_through_resource_preflight() {
    let db = parse_database(KDBX3_FIXTURE, fixture_key()).expect("open KDBX 3.1 fixture");
    assert_eq!(db.config.version, DatabaseVersion::KDB3(1));
    assert_eq!(db.root().name, "sample");
}

#[test]
fn master_key_change_force_once_survives_kdbx41_save_and_reopen() {
    let mut db = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");
    db.meta.master_key_change_force = Some(30);
    db.meta.master_key_change_force_once = Some(true);

    let mut output = Vec::new();
    db.save(&mut output, fixture_key())
        .expect("save one-shot master-key policy");

    let xml = Database::get_xml(&mut output.as_slice(), fixture_key())
        .expect("extract saved KDBX XML");
    let xml = String::from_utf8(xml).expect("KDBX XML is UTF-8");
    assert!(xml.contains("<MasterKeyChangeForce>30</MasterKeyChangeForce>"));
    assert!(xml.contains("<MasterKeyChangeForceOnce>True</MasterKeyChangeForceOnce>"));

    let reopened = Database::parse(&output, fixture_key()).expect("reopen saved KDBX");
    assert_eq!(reopened.meta.master_key_change_force, Some(30));
    assert_eq!(reopened.meta.master_key_change_force_once, Some(true));
}


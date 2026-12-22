//! Regression tests using the upstream KeePassXC-generated KDBX 4.1 fixture.
#![forbid(unsafe_code)]

use keepass::{config::DatabaseVersion, db::Database, DatabaseKey};

const FIXTURE: &[u8] = include_bytes!("fixtures/test_db_kdbx41_features.kdbx");
const PASSWORD: &str = "demopass";

fn fixture_key() -> DatabaseKey {
    DatabaseKey::new().with_password(PASSWORD)
}

#[test]
fn opens_real_kdbx41_fixture_and_reports_exact_version() {
    let db = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");
    assert_eq!(db.config.version, DatabaseVersion::KDB4(1));
    assert!(!db.root().tags.is_empty(), "fixture exercises group tags");
    assert!(
        db.root().entries().any(|entry| !entry.quality_check),
        "fixture exercises QualityCheck=false"
    );
}

#[test]
fn kdbx41_fixture_survives_two_save_reopen_cycles_without_model_loss() {
    let original = Database::parse(FIXTURE, fixture_key()).expect("open KDBX 4.1 fixture");

    let mut first_save = Vec::new();
    original
        .save(&mut first_save, fixture_key())
        .expect("save KDBX 4.1");
    let first_reopen =
        Database::parse(&first_save, fixture_key()).expect("reopen first save");
    assert_eq!(
        first_reopen, original,
        "first round trip changed the database model"
    );
    assert_eq!(first_reopen.config.version, DatabaseVersion::KDB4(1));

    let mut second_save = Vec::new();
    first_reopen
        .save(&mut second_save, fixture_key())
        .expect("save second generation");
    let second_reopen =
        Database::parse(&second_save, fixture_key()).expect("reopen second save");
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
    let xml =
        Database::get_xml(&mut output.as_slice(), fixture_key()).expect("extract XML");
    let xml = String::from_utf8(xml).expect("KDBX XML is UTF-8");

    assert!(xml.contains("<EnableSearching>null</EnableSearching>"));
    assert!(xml.contains("<EnableAutoType>null</EnableAutoType>"));
    assert!(xml.contains("<DataTransferObfuscation>0</DataTransferObfuscation>"));
}

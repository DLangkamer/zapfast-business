//! Opening an archive written by ZapFast Business 0.26.16, the last version
//! before the 0.22.2 upstream sync, must lose nothing.

use std::collections::BTreeMap;

use rusqlite::{Connection, types::Value};

use super::{Archive, ScheduledKind, encryption};

const FIXTURE: &str = include_str!("fixtures/business-0.26.16.sql");
const GROUP: &str = "fixture@g.us";
const KEY: [u8; 32] = [7; 32];

type Columns = BTreeMap<String, Vec<String>>;
type Rows = BTreeMap<String, Vec<Vec<Value>>>;

fn names(connection: &Connection, sql: &str, column: usize) -> Vec<String> {
    connection
        .prepare(sql)
        .unwrap()
        .query_map([], |row| row.get(column))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn columns(connection: &Connection) -> Columns {
    names(
        connection,
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
        0,
    )
    .into_iter()
    .map(|table| {
        let columns = names(connection, &format!("PRAGMA table_info({table})"), 1);
        (table, columns)
    })
    .collect()
}

/// Every row of `tables`, reading only the columns the old version had.
fn rows(connection: &Connection, tables: &Columns) -> Rows {
    tables
        .iter()
        .map(|(table, columns)| {
            let sql = format!(
                "SELECT {} FROM {table} ORDER BY rowid",
                columns
                    .iter()
                    .map(|name| format!("\"{name}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            let rows = connection
                .prepare(&sql)
                .unwrap()
                .query_map([], |row| (0..columns.len()).map(|at| row.get(at)).collect())
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (table.clone(), rows)
        })
        .collect()
}

#[test]
fn an_archive_from_business_0_26_16_opens_without_losing_a_row() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("archive.db");
    let (tables, before) = {
        let connection = encryption::open(&path, &KEY).unwrap();
        connection.execute_batch(FIXTURE).unwrap();
        let tables = columns(&connection);
        let before = rows(&connection, &tables);
        (tables, before)
    };
    assert_eq!(tables.len(), 32);
    assert!(before.values().all(|rows| !rows.is_empty()));

    // Twice: the migration must also be harmless on the next start.
    for _ in 0..2 {
        let archive = Archive::open_with_key(&path, &KEY).unwrap();
        let after = rows(&archive.connection, &tables);
        for (table, rows) in &before {
            assert_eq!(&after[table], rows, "{table} changed");
        }

        let chats = archive.chats().unwrap();
        let group = chats.iter().find(|chat| chat.id == GROUP).unwrap();
        assert_eq!(
            group.group_description.as_deref(),
            Some("Descricao ficticia")
        );
        let deleted = archive.message(GROUP, "m2").unwrap().unwrap();
        assert!(deleted.revoked);
        assert_eq!(deleted.content.summary(), "apagada pelo contato");

        assert!(
            archive
                .crm_columns()
                .unwrap()
                .iter()
                .any(|c| c.id == "col1")
        );
        assert_eq!(archive.crm_deals().unwrap()[0].value_cents, 12345);
        assert_eq!(archive.crm_followups().unwrap().len(), 1);
        assert_eq!(archive.crm_tasks().unwrap().len(), 2);
        assert_eq!(archive.crm_projects().unwrap().len(), 1);
        assert_eq!(archive.quick_replies().unwrap().len(), 1);
        assert_eq!(archive.broadcast_lists().unwrap().len(), 1);
        assert_eq!(archive.labels().unwrap().len(), 1);
        assert!(archive.contact_origin(GROUP).unwrap().is_some());
        assert_eq!(archive.list_ad_mappings().unwrap().len(), 1);
        assert_eq!(archive.list_text_attribution_rules().unwrap().len(), 1);
        assert_eq!(archive.list_meta_conversions(10).unwrap().len(), 1);
        let scheduled = archive.scheduled_messages().unwrap();
        assert_eq!(scheduled[0].quoting, Some("m1".into()));
        assert_eq!(scheduled[1].kind, ScheduledKind::Voice);
        assert_eq!(scheduled[1].voice.as_deref(), Some(&[0.5][..]));
    }
}

#[test]
fn a_description_fetched_since_the_update_wins_over_the_old_column() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("archive.db");
    encryption::open(&path, &KEY)
        .unwrap()
        .execute_batch(FIXTURE)
        .unwrap();
    Archive::open_with_key(&path, &KEY)
        .unwrap()
        .set_group_description(GROUP, "")
        .unwrap();
    let archive = Archive::open_with_key(&path, &KEY).unwrap();
    let group = archive.chat(GROUP).unwrap().unwrap();
    assert_eq!(group.group_description.as_deref(), Some(""));
}

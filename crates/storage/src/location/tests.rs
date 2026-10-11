use super::*;

fn environment(itil_db: Option<&str>, xdg: Option<&str>, home: Option<&str>) -> Environment {
    Environment {
        itil_db: itil_db.map(OsString::from),
        xdg_data_home: xdg.map(OsString::from),
        home: home.map(OsString::from),
    }
}

#[test]
fn the_default_path_is_under_the_home_data_folder() {
    let path = resolve_database_path(None, &environment(None, None, Some("/home/ann"))).unwrap();
    assert_eq!(
        path,
        PathBuf::from("/home/ann/.local/share/itil-mngr/itil.db")
    );
}

#[test]
fn xdg_data_home_replaces_the_home_data_folder() {
    let path =
        resolve_database_path(None, &environment(None, Some("/data"), Some("/home/ann"))).unwrap();
    assert_eq!(path, PathBuf::from("/data/itil-mngr/itil.db"));
}

#[test]
fn an_empty_xdg_data_home_is_ignored() {
    let path =
        resolve_database_path(None, &environment(None, Some(""), Some("/home/ann"))).unwrap();
    assert_eq!(
        path,
        PathBuf::from("/home/ann/.local/share/itil-mngr/itil.db")
    );
}

#[test]
fn itil_db_beats_the_default() {
    let path =
        resolve_database_path(None, &environment(Some("/x/a.db"), Some("/data"), None)).unwrap();
    assert_eq!(path, PathBuf::from("/x/a.db"));
}

#[test]
fn an_explicit_path_beats_itil_db() {
    let explicit = Path::new("/y/b.db");
    let path =
        resolve_database_path(Some(explicit), &environment(Some("/x/a.db"), None, None)).unwrap();
    assert_eq!(path, explicit);
}

#[test]
fn without_any_hint_there_is_no_path() {
    let result = resolve_database_path(None, &environment(None, None, None));
    assert!(matches!(result, Err(StorageError::NoHomeDirectory)));
}

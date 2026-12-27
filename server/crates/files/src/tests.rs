use std::os::unix::fs::symlink;

use moop_core::files::PlaceKind;

use super::*;

struct Fixture {
    home: PathBuf,
    outside: PathBuf,
    files: LocalFiles,
    _dir: tempfile::TempDir,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let (home, outside) = (dir.path().join("home"), dir.path().join("outside"));
    fs::create_dir_all(home.join("projects")).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(home.join("a.txt"), "hello").unwrap();
    fs::write(outside.join("secret"), "secret").unwrap();
    let files = LocalFiles::new(vec![Place {
        name: "Home".into(),
        path: home.clone(),
        kind: PlaceKind::Home,
    }]);
    Fixture { home, outside, files, _dir: dir }
}

fn kind<T>(result: io::Result<T>) -> ErrorKind {
    result.err().expect("should fail").kind()
}

#[test]
fn lists_folders_first() {
    let f = fixture();
    let names: Vec<_> = f.files.list(&f.home).unwrap().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["projects", "a.txt"]);
}

#[test]
fn nothing_outside_the_places_is_reachable() {
    let f = fixture();
    let secret = f.outside.join("secret");
    assert_eq!(kind(f.files.open(&secret)), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.open(&f.home.join("../outside/secret"))), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.delete(&secret)), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.upload(&f.outside.join("new"))), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.copy(&secret, &f.home)), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.rename(&f.home.join("a.txt"), "../b")), ErrorKind::PermissionDenied);
}

#[test]
fn links_leading_outside_are_not_followed() {
    let f = fixture();
    symlink(&f.outside, f.home.join("link")).unwrap();
    assert_eq!(kind(f.files.list(&f.home.join("link"))), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.open(&f.home.join("link/secret"))), ErrorKind::PermissionDenied);
    f.files.delete(&f.home.join("link")).unwrap();
    assert!(f.outside.join("secret").exists(), "deleting a link must keep its target");
}

#[test]
fn a_place_itself_cannot_be_deleted_or_renamed() {
    let f = fixture();
    assert_eq!(kind(f.files.delete(&f.home)), ErrorKind::PermissionDenied);
    assert_eq!(kind(f.files.rename(&f.home, "x")), ErrorKind::PermissionDenied);
}

#[test]
fn copies_pick_a_free_name() {
    let f = fixture();
    let file = f.home.join("a.txt");
    f.files.copy(&file, &f.home).unwrap();
    f.files.copy(&file, &f.home).unwrap();
    assert_eq!(fs::read_to_string(f.home.join("a (3).txt")).unwrap(), "hello");
}

#[test]
fn a_folder_cannot_go_inside_itself() {
    let f = fixture();
    let projects = f.home.join("projects");
    f.files.create_folder(&projects.join("inner")).unwrap();
    assert_eq!(kind(f.files.copy(&projects, &projects.join("inner"))), ErrorKind::InvalidInput);
}

#[test]
fn renaming_never_overwrites() {
    let f = fixture();
    f.files.create_file(&f.home.join("b.txt")).unwrap();
    assert_eq!(kind(f.files.rename(&f.home.join("a.txt"), "b.txt")), ErrorKind::AlreadyExists);
    f.files.rename(&f.home.join("a.txt"), "c.txt").unwrap();
    assert!(f.home.join("c.txt").exists());
}

#[test]
fn an_interrupted_upload_leaves_nothing_behind() {
    let f = fixture();
    let target = f.home.join("new.bin");
    let mut upload = f.files.upload(&target).unwrap();
    upload.write_all(b"half").unwrap();
    assert!(!target.exists());
    drop(upload);
    assert_eq!(fs::read_dir(&f.home).unwrap().count(), 2);

    let mut upload = f.files.upload(&target).unwrap();
    upload.write_all(b"whole").unwrap();
    upload.finish().unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"whole");
}

#[test]
fn archives_files_and_folder_trees_together() {
    let f = fixture();
    fs::write(f.home.join("projects/main.py"), "print(1)").unwrap();
    let mut bytes = Vec::new();
    f.files.archive(&[f.home.join("projects"), f.home.join("a.txt")], &mut bytes).unwrap();
    let mut zip = zip::ZipArchive::new(io::Cursor::new(bytes)).unwrap();
    let mut text = |name| io::read_to_string(zip.by_name(name).unwrap()).unwrap();
    assert_eq!(text("projects/main.py"), "print(1)");
    assert_eq!(text("a.txt"), "hello");
    let secret = f.outside.join("secret");
    assert_eq!(kind(f.files.archive(&[secret], &mut Vec::new())), ErrorKind::PermissionDenied);
}

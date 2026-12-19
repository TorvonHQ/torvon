//! Hostile or oversized trees end, are accounted for, and never stop the walk.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use torvon_vfs::{
    DirectorySource, ExcludeSet, FileSource, SkipCounters, SkipReason, SourceFile, WalkLimits,
};

fn put(root: &Path, relative: &str, content: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("a file path has a parent")).expect("make dirs");
    fs::write(path, content).expect("write file");
}

fn open_with(root: &Path, limits: WalkLimits) -> DirectorySource {
    let excludes = ExcludeSet::new(true, &[], None).expect("valid");
    DirectorySource::open(root, limits, &excludes).expect("open")
}

fn limits(max_file_size: u64, max_depth: usize) -> WalkLimits {
    WalkLimits {
        max_file_size,
        max_depth,
    }
}

fn names(source: &impl FileSource) -> Vec<String> {
    source
        .files()
        .iter()
        .map(|file| file.path.clone())
        .collect()
}

fn count(counters: SkipCounters, reason: SkipReason) -> u64 {
    counters.count(reason)
}

/// Makes `link` point at `target`; false when this platform or account cannot.
fn make_symlink(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let result = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let result = if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    };
    #[cfg(windows)]
    if result.is_err() && target.is_dir() {
        return note_if_missing(make_junction(target, link));
    }
    note_if_missing(result.is_ok())
}

fn note_if_missing(made: bool) -> bool {
    if !made {
        eprintln!("note: cannot create a symlink here; the test returns early");
    }
    made
}

/// A directory junction needs no special privilege on Windows and is a reparse point
/// like a symlink, so it exercises the same decision when symlinks are not allowed.
#[cfg(windows)]
fn make_junction(target: &Path, link: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn a_file_at_the_size_limit_is_read_and_one_byte_over_is_skipped() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "under.txt", &[b'a'; 9]);
    put(dir.path(), "exact.txt", &[b'a'; 10]);
    put(dir.path(), "over.txt", &[b'a'; 11]);
    let source = open_with(dir.path(), limits(10, 32));
    assert_eq!(names(&source), ["exact.txt", "under.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::TooLarge), 1);
    assert_eq!(source.skipped().total(), 1);
}

#[test]
fn a_size_limit_of_zero_keeps_only_empty_files() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "empty.txt", b"");
    put(dir.path(), "one.txt", b"x");
    let source = open_with(dir.path(), limits(0, 32));
    assert_eq!(names(&source), ["empty.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::TooLarge), 1);
}

fn depth_tree() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", b"x");
    put(dir.path(), "d/b.txt", b"x");
    put(dir.path(), "d/e/c.txt", b"x");
    put(dir.path(), "d/e/f/g.txt", b"x");
    dir
}

#[test]
fn entries_one_level_past_the_depth_limit_are_counted_and_not_entered() {
    let dir = depth_tree();
    let source = open_with(dir.path(), limits(1024, 2));
    assert_eq!(names(&source), ["a.txt", "d/b.txt"]);
    // `d/e/c.txt` and the directory `d/e/f` are counted; `g.txt` is never reached.
    assert_eq!(count(source.skipped(), SkipReason::TooDeep), 2);
}

#[test]
fn a_depth_limit_of_zero_counts_every_child_of_the_root() {
    let dir = depth_tree();
    let source = open_with(dir.path(), limits(1024, 0));
    assert!(source.files().is_empty());
    assert_eq!(count(source.skipped(), SkipReason::TooDeep), 2);
}

#[test]
fn entries_exactly_at_the_depth_limit_are_offered() {
    let dir = depth_tree();
    let source = open_with(dir.path(), limits(1024, 4));
    assert_eq!(source.files().len(), 4);
    assert_eq!(source.skipped().total(), 0);
}

#[test]
fn a_symlink_to_a_file_outside_the_root_is_skipped_and_counted() {
    let dir = TempDir::new().expect("temp dir");
    let outside = TempDir::new().expect("temp dir");
    put(outside.path(), "secret.txt", b"outside");
    put(dir.path(), "a.txt", b"x");
    if !make_symlink(
        &outside.path().join("secret.txt"),
        &dir.path().join("link.txt"),
    ) {
        return;
    }
    let source = open_with(dir.path(), WalkLimits::default());
    assert_eq!(names(&source), ["a.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::SymlinkOutsideRoot), 1);
}

#[test]
fn a_symlink_inside_the_root_is_not_followed_and_the_target_is_offered_once() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "real.txt", b"x");
    if !make_symlink(&dir.path().join("real.txt"), &dir.path().join("alias.txt")) {
        return;
    }
    let source = open_with(dir.path(), WalkLimits::default());
    assert_eq!(names(&source), ["real.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::Symlink), 1);
}

#[test]
fn a_symlink_cycle_ends_the_walk() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "sub/a.txt", b"x");
    if !make_symlink(dir.path(), &dir.path().join("sub").join("loop")) {
        return;
    }
    let source = open_with(dir.path(), WalkLimits::default());
    assert_eq!(names(&source), ["sub/a.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::Symlink), 1);
}

#[test]
fn a_symlink_to_the_parent_of_the_root_is_outside_the_root() {
    let outer = TempDir::new().expect("temp dir");
    let root = outer.path().join("root");
    put(&root, "a.txt", b"x");
    put(outer.path(), "sibling.txt", b"x");
    if !make_symlink(outer.path(), &root.join("up")) {
        return;
    }
    let source = open_with(&root, WalkLimits::default());
    assert_eq!(names(&source), ["a.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::SymlinkOutsideRoot), 1);
}

#[cfg(unix)]
#[test]
fn a_named_pipe_is_special_and_never_read() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", b"x");
    let made = std::process::Command::new("mkfifo")
        .arg(dir.path().join("pipe"))
        .status()
        .is_ok_and(|status| status.success());
    if !made {
        return;
    }
    let source = open_with(dir.path(), WalkLimits::default());
    assert_eq!(names(&source), ["a.txt"]);
    assert_eq!(count(source.skipped(), SkipReason::Special), 1);
}

fn first_file(source: &DirectorySource) -> SourceFile {
    source.files().first().expect("one file").clone()
}

#[test]
fn a_file_deleted_after_open_is_unreadable_and_counted() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", b"x");
    let source = open_with(dir.path(), WalkLimits::default());
    let file = first_file(&source);
    fs::remove_file(dir.path().join("a.txt")).expect("remove");
    assert_eq!(source.read(&file), Err(SkipReason::Unreadable));
    assert_eq!(count(source.skipped(), SkipReason::Unreadable), 1);
}

#[test]
fn text_is_read_and_a_nul_byte_makes_a_file_binary_whatever_its_name() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.png", b"plain text in a picture name");
    put(dir.path(), "b.rs", b"fn main() {}\0");
    let source = open_with(dir.path(), WalkLimits::default());
    let files: Vec<SourceFile> = source.files().to_vec();
    assert_eq!(files[0].path, "a.png");
    assert_eq!(
        source.read(&files[0]),
        Ok(b"plain text in a picture name".to_vec())
    );
    assert_eq!(source.read(&files[1]), Err(SkipReason::Binary));
    assert_eq!(count(source.skipped(), SkipReason::Binary), 1);
}

#[test]
fn a_file_that_grows_after_open_is_still_bounded() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", b"small");
    let source = open_with(dir.path(), limits(10, 32));
    let file = first_file(&source);
    fs::write(dir.path().join("a.txt"), [b'a'; 1000]).expect("grow");
    assert_eq!(source.read(&file), Err(SkipReason::TooLarge));
    assert_eq!(count(source.skipped(), SkipReason::TooLarge), 1);
}

#[test]
fn no_counter_or_error_text_carries_key_material() {
    let key = "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASC\n-----END PRIVATE KEY-----\n";
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "id.pem", key.as_bytes());
    put(dir.path(), "id.bin", format!("\0{key}").as_bytes());
    let source = open_with(dir.path(), limits(40, 32));
    let mut texts = vec![format!("{:?}", source.skipped())];
    for file in source.files() {
        texts.push(format!("{:?}", source.read(file)));
    }
    texts.push(format!("{:?}", source.skipped()));
    for text in texts {
        assert!(
            !text.contains("PRIVATE KEY") && !text.contains("MIIE"),
            "{text}"
        );
    }
}

#[test]
fn every_visited_entry_is_offered_or_counted_once() {
    let outside = TempDir::new().expect("temp dir");
    put(outside.path(), "x.txt", b"x");
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "ok.txt", b"x");
    put(dir.path(), "big.txt", &[b'a'; 50]);
    put(dir.path(), "d/ok2.txt", b"x");
    put(dir.path(), "d/e/deep.txt", b"x");
    put(dir.path(), "node_modules/ignored.txt", b"x");
    let linked = make_symlink(&outside.path().join("x.txt"), &dir.path().join("link.txt"));
    let source = open_with(dir.path(), limits(10, 2));
    // Visited and not excluded: ok.txt, big.txt, d, d/ok2.txt, d/e, d/e/deep.txt (too deep)
    // and, where it can be made, link.txt. Directories are not files, so they are not counted.
    assert_eq!(names(&source), ["d/ok2.txt", "ok.txt"]);
    let counters = source.skipped();
    assert_eq!(count(counters, SkipReason::TooLarge), 1);
    assert_eq!(count(counters, SkipReason::TooDeep), 1);
    assert_eq!(counters.total(), 2 + u64::from(linked));
}

#[test]
fn a_file_swapped_for_a_link_to_outside_after_open_is_refused() {
    let dir = TempDir::new().expect("temp dir");
    let outside = TempDir::new().expect("temp dir");
    put(outside.path(), "secret.txt", b"outside");
    put(dir.path(), "a/b.txt", b"inside");
    let source = open_with(dir.path(), WalkLimits::default());
    let file = first_file(&source);
    fs::remove_dir_all(dir.path().join("a")).expect("remove");
    if !make_symlink(outside.path(), &dir.path().join("a")) {
        return;
    }
    let result = source.read(&file);
    assert!(
        matches!(
            result,
            Err(SkipReason::SymlinkOutsideRoot | SkipReason::Unreadable)
        ),
        "{result:?}"
    );
    assert_eq!(source.skipped().total(), 1);
}

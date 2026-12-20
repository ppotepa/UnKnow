//! Tests of publishing a save with a link operation that is forced to fail or watched at the moment it runs.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::{fs, io};

use town::speech::Volume;
use world::{Params, Scenario};

use crate::chat_script::Cmd;
use crate::save::codec::Save;
use crate::save::publish::{publish_with, HardLink, Link, NoSafePublish};
use crate::save::replay::resume;
use crate::save::{Options, Session, START};

const T: u64 = START + 5400;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("uk-publish-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn text() -> String {
    let opts = Options { will: "rules".into(), learn: "off".into(), affect: false, living: false, group: false, culture: false, visitor: true, speech: false, features: Default::default() };
    let params = Params { seed: 1, scenario: Scenario::Town, ..Params::default() };
    let mut s = Session::new(&params, &opts, false).unwrap();
    s.input(Cmd::Speak { at: T, volume: Volume::Say, to: None, text: "Hello.".into() });
    s.advance_to(T + 60);
    s.save().encode()
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// A link that always fails with the given error.
struct Failing(fn() -> io::Error);

impl Link for Failing {
    fn link(&self, _: &Path, _: &Path) -> io::Result<()> {
        Err((self.0)())
    }
}

/// The real link, watched: what a reader sees just before and just after the name appears.
struct Watched {
    before: RefCell<Option<bool>>,
    after: RefCell<Option<String>>,
}

impl Link for Watched {
    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        *self.before.borrow_mut() = Some(to.exists());
        HardLink.link(from, to)?;
        *self.after.borrow_mut() = Some(fs::read_to_string(to).unwrap());
        Ok(())
    }
}

#[test]
fn a_place_without_links_gets_an_explicit_error_and_no_target() {
    let dir = folder("unsupported");
    let target = dir.join("a.save");
    let e = publish_with(&Failing(|| io::Error::from(io::ErrorKind::Unsupported)), &target, text().as_bytes()).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::Unsupported);
    assert!(e.get_ref().is_some_and(|inner| inner.is::<NoSafePublish>()), "{e}");
    assert!(names(&dir).is_empty(), "no target and no scratch file: {:?}", names(&dir));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_access_denied_link_is_passed_on_as_it_is_and_creates_nothing() {
    let dir = folder("denied");
    let target = dir.join("a.save");
    let e = publish_with(&Failing(|| io::Error::from(io::ErrorKind::PermissionDenied)), &target, b"x").unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
    assert!(e.get_ref().map_or(true, |inner| !inner.is::<NoSafePublish>()), "a refusal is not 'unsupported'");
    assert!(names(&dir).is_empty(), "{:?}", names(&dir));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_failure_before_publishing_leaves_no_target() {
    let dir = folder("before");
    // The scratch file cannot be made: the folder is not there. The link is never asked.
    let e = publish_with(&Failing(|| panic!("the link must not run")), &dir.join("missing").join("a.save"), b"x").unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::NotFound);
    assert!(names(&dir).is_empty(), "{:?}", names(&dir));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_reader_at_the_moment_of_publishing_sees_no_target_or_a_complete_save() {
    let dir = folder("moment");
    let target = dir.join("a.save");
    let body = text();
    let watch = Watched { before: RefCell::new(None), after: RefCell::new(None) };
    publish_with(&watch, &target, body.as_bytes()).unwrap();
    assert_eq!(*watch.before.borrow(), Some(false), "no target before the link");
    let seen = watch.after.borrow().clone().expect("the link ran");
    assert_eq!(seen, body, "the first thing a reader can see is the whole file");
    let save = Save::decode(&seen).unwrap();
    assert!(resume(&save, false).is_ok());
    assert_eq!(names(&dir), ["a.save"], "the scratch file is gone");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_foreign_target_stays_untouched_whatever_the_link_does() {
    let dir = folder("foreign");
    let target = dir.join("a.save");
    fs::write(&target, "someone else's").unwrap();
    let e = publish_with(&HardLink, &target, text().as_bytes()).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
    let e = publish_with(&Failing(|| io::Error::from(io::ErrorKind::Unsupported)), &target, b"x").unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::Unsupported);
    assert_eq!(fs::read_to_string(&target).unwrap(), "someone else's");
    assert_eq!(names(&dir), ["a.save"], "no scratch file is left");
    let _ = fs::remove_dir_all(&dir);
}

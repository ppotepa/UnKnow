//! The command line: good values are read, bad ones are named.

use super::*;

fn read(list: &[&str]) -> Result<Options, String> {
    try_parse_options(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn refusal(list: &[&str]) -> String {
    read(list).err().unwrap_or_else(|| panic!("{list:?} was read"))
}

#[test]
fn a_good_seed_is_read() {
    assert_eq!(read(&["--seed", "7", "--windowed", "--people", "20"]).map(|o| (o.seed, o.people)), Ok((7, 20)));
}

#[test]
fn a_word_for_a_number_is_refused_with_the_option_and_the_text() {
    for name in ["--seed", "--scale", "--frames", "--people", "--warp", "--mute", "--palette", "--board", "--zoom", "--volume"] {
        let said = refusal(&[name, "abc"]);
        assert!(said.contains(name) && said.contains("abc"), "{said}");
    }
}

#[test]
fn a_missing_value_is_refused() {
    assert_eq!(refusal(&["--seed"]), "Missing value for --seed");
    assert_eq!(refusal(&["--dev", "--shot"]), "Missing value for --shot");
}

#[test]
fn an_unknown_size_is_refused() {
    assert!(refusal(&["--size", "big"]).contains("big"));
    assert!(refusal(&["--size", "10x480"]).contains("10x480"));
    assert_eq!(read(&["--size", "1280x720"]).map(|o| o.size), Ok(44));
}

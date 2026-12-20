use super::*;
use art::asset::{draw_tile, kind_name, kinds};
use art::CATEGORIES;
use art::people::Person;

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

fn draw_request(s: &str) -> Request {
    match parse(&words(s)) {
        Ok(Command::Draw(r)) => r,
        other => panic!("'{s}' should draw, got {other:?}"),
    }
}

#[test]
fn a_joint_sheet_is_asked_by_kind_and_refused_when_unknown() {
    match parse(&words("joints fence --seed 3 --out x.png")) {
        Ok(Command::Joints(r)) => {
            assert_eq!((r.kind, r.seed, r.out.as_str()), (Some(art::joint::Kind::Fence), 3, "x.png"));
            assert_eq!(art::joint::sheet(r.kind.unwrap(), r.seed, r.size).len(), 22);
        }
        other => panic!("joints fence should draw, got {other:?}"),
    }
    assert!(matches!(parse(&words("joints river")), Ok(Command::Joints(_))));
    assert!(matches!(parse(&words("joints all")), Ok(Command::Joints(JointRequest { kind: None, .. }))));
    assert!(parse(&words("joints moat")).is_err(), "no such kind");
    assert!(parse(&words("joints")).is_err(), "a kind is needed");
}

#[test]
fn the_list_names_every_category() {
    let text = listing();
    for cat in CATEGORIES {
        assert!(text.lines().any(|l| l == cat.name()), "no line for {}", cat.name());
        for (kind, _) in kinds(cat) {
            assert!(text.lines().any(|l| l == format!("  {kind}")), "no line for {kind}");
        }
    }
    assert_eq!(parse(&[]), Ok(Command::List));
    assert_eq!(parse(&words("--list")), Ok(Command::List));
}

#[test]
fn the_same_arguments_write_the_same_bytes() {
    for line in [
        "lighting lamp --seeds 1..6 --night",
        "characters figure --seed 3 --lod all --param build=stocky --param step=all",
        "particles smoke --param step=all --scale 2",
        "architecture fence --seeds 2..4 --lod 16",
    ] {
        let a = render(&draw_request(line));
        let b = render(&draw_request(line));
        let (pa, pb) = (art::png::encode_rgb(a.w as u32, a.h as u32, &a.rgb), art::png::encode_rgb(b.w as u32, b.h as u32, &b.rgb));
        assert_eq!(pa, pb, "'{line}' drew different bytes");
        assert_eq!(&pa[1..4], b"PNG");
    }
}

#[test]
fn an_atlas_takes_a_category_and_no_kind() {
    match parse(&words("--atlas items --out D:/x --seeds 1..2 --lod all")) {
        Ok(Command::Atlas(r)) => {
            assert_eq!(r.category, Category::Items);
            assert_eq!((r.seeds, r.lods, r.out, r.scale), (vec![1, 2], vec![16, 32], "D:/x".to_string(), ATLAS_SCALE));
        }
        other => panic!("an atlas should parse, got {other:?}"),
    }
    assert!(parse(&words("--atlas items crate")).unwrap_err().contains("not wanted"));
    assert!(parse(&words("--atlas items --param step=1")).unwrap_err().contains("no --param"));
    assert!(parse(&words("--atlas nonsense")).unwrap_err().contains("terrain"));
}

#[test]
fn a_bad_name_is_refused() {
    let err = |s: &str| parse(&words(s)).expect_err(s);
    let e = err("nonsense lamp");
    assert!(e.contains("terrain") && e.contains("lighting"), "{e}");
    let e = err("lighting nonsense");
    assert!(e.contains("lamp") && e.contains("torch"), "{e}");
    let e = err("characters figure --param hat=1");
    assert!(e.contains("build") && e.contains("facing"), "{e}");
    let e = err("characters figure --param build=tiny");
    assert!(e.contains("slight"), "{e}");
    assert!(err("characters portrait --param facing=up").contains("no parameter 'facing'"));
    assert!(err("creatures boar --seed 1 --seeds 1..2").contains("either"));
    assert!(err("creatures boar --seeds 5..2").contains("A <= B"));
    assert!(err("creatures boar --scale 0").contains("--scale"));
    assert!(err("creatures boar --lod 4").contains("--lod"));
    assert!(err("items crate --param step=1").contains("no parameter 'step'"));
    assert!(err("items crate --param step=1 --param step=2").contains("no parameter 'step'"));
    assert!(err("creatures boar --bogus").contains("--bogus"));
}

#[test]
fn every_category_draws_by_name() {
    for cat in CATEGORIES {
        for leaf in cat.leaves() {
            let name = kind_name(leaf);
            let pic = render(&draw_request(&format!("{} {name}", cat.name())));
            assert!(pic.w > 0 && pic.h > 0, "{} {name} drew nothing", cat.name());
            assert_eq!(pic.rgb.len(), pic.w * pic.h * 3);
        }
    }
    for leaf in art::all_leaves() {
        let who = Person::from_seed(5);
        assert_eq!(draw_tile(leaf, &who, 5, 32), art::draw(leaf, 5, 32), "{leaf:?} is drawn differently");
    }
}

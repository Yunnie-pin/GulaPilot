use super::Crossing;
use crate::params::Params;

fn crossing(op: &str) -> Crossing {
    Crossing::new(&Params::from([("op".into(), op.into()), ("percent".into(), "20".into())])).unwrap()
}

#[test]
fn fires_once_when_the_level_drops_below() {
    let mut low = crossing("below");
    let fired: Vec<bool> = [21, 20, 19, 18, 25, 19].map(|level| low.update(level)).into();
    assert_eq!(fired, [false, false, true, false, false, true]);
}

#[test]
fn the_first_reading_never_fires() {
    assert!(!crossing("below").update(10));
    assert!(!crossing("above").update(90));
}

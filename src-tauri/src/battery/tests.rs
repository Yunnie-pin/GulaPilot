use super::Threshold;
use crate::params::Params;

fn threshold(op: &str) -> Threshold {
    Threshold::new(&Params::from([("op".into(), op.into()), ("percent".into(), "20".into())])).unwrap()
}

#[test]
fn is_crossed_only_at_the_moment_it_starts_to_match() {
    let low = threshold("below");
    let crossed: Vec<bool> = [21, 20, 19, 18, 25, 19].windows(2).map(|pair| low.is_crossed(pair[0], pair[1])).collect();
    assert_eq!(crossed, [false, true, false, false, true]);
    assert!(threshold("above").is_crossed(20, 21));
}

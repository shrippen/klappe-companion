//! The list of text keys.

use std::collections::HashSet;

use super::*;

#[test]
fn all_keys_are_unique_and_cover_every_point() {
    let keys = all_keys();
    let unique: HashSet<_> = keys.iter().collect();
    assert_eq!(unique.len(), keys.len(), "duplicate key");

    let fx = fixture();
    let mut tripod = fx.sheet.clone();
    tripod.setups[0].movement = Some(Bewegung::Tripod);
    tripod.setups[0].ring.kind = Some(FokusringArt::Engraved);
    for sheet in [&fx.sheet, &tripod] {
        for point in sheet.points_of_day(fx.day).unwrap() {
            assert!(unique.contains(&point.key), "missing {}", point.key);
        }
    }
}

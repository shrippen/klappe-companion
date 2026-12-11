use super::*;

const COLUMNS: usize = 32;
const ROWS: usize = 24;

/// Y, Cb, Cr of a linear colour.
fn ycc(r: f64, g: f64, b: f64) -> [f64; 3] {
    let y = 0.299 * r + 0.587 * g + 0.114 * b;

    [y, 128.0 + (b - y) / 1.772, 128.0 + (r - y) / 1.402]
}

fn green(light: f64) -> [f64; 3] {
    ycc(0.3 * light, light, 0.35 * light)
}

fn grey(light: f64) -> [f64; 3] {
    ycc(light, light, light)
}

fn frame(exposure: f64, paint: impl Fn(usize, usize) -> [f64; 3]) -> Frame {
    let cells = (0..COLUMNS * ROWS).flat_map(|i| paint(i / COLUMNS, i % COLUMNS));

    Frame {
        columns: COLUMNS,
        exposure,
        cells: cells.collect(),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.02
}

#[test]
fn an_even_wall_is_even() {
    let wall = wall(&frame(2000.0, |_, _| green(80.0)), Response::PLAIN).unwrap();

    assert_eq!(wall.screen, Some(Screen::Green));
    assert!(near(wall.even, 1.0), "{}", wall.even);
    assert!(near(wall.low, 0.0) && near(wall.high, 0.0));
    assert_eq!((wall.dark_spot, wall.bright_spot), (None, None));
    assert!(wall.stops.iter().all(Option::is_some));
}

#[test]
fn a_stop_less_light_is_one_stop_down() {
    // The left quarter has half the light.
    let wall = wall(
        &frame(2000.0, |_, c| green(if c < 8 { 40.0 } else { 80.0 })),
        Response::PLAIN,
    )
    .unwrap();

    assert!(near(wall.stops[0].unwrap(), -1.0), "{:?}", wall.stops[0]);
    assert!(near(wall.stops[20].unwrap(), 0.0));
    assert!(near(wall.even, 0.75), "{}", wall.even);
    assert!(near(wall.low, -1.0) && near(wall.high, 0.0));
    assert!(near(wall.profile[0].unwrap().mid, -1.0));
    assert!(near(wall.profile[31].unwrap().mid, 0.0));
}

#[test]
fn a_blue_wall_is_found() {
    let wall = wall(
        &frame(2000.0, |_, _| ycc(15.0, 35.0, 90.0)),
        Response::PLAIN,
    )
    .unwrap();

    assert_eq!(wall.screen, Some(Screen::Blue));
}

/// A lime paper in slanting light, as the Pixel 4 read it (11.12.2026): its middle was left out and
/// the rest called even.
#[test]
fn a_pale_green_is_screen_too() {
    let lime = |_, c| match c {
        0..=9 => ycc(50.0, 74.0, 18.0),
        10..=20 => ycc(71.0, 84.0, 32.0),
        _ => ycc(84.0, 108.0, 28.0),
    };
    let wall = wall(&frame(2000.0, lime), Response::PLAIN).unwrap();

    assert_eq!(wall.screen, Some(Screen::Green));
    let seen = wall.stops.iter().flatten().count();
    assert_eq!(seen, wall.stops.len(), "every cell is wall");
}

/// The camera cuts about 3 off the bottom, so a dark grey loses its weakest channel and looks like a
/// pale green (recorded on the Pixel 4: 2.8, 3.1, 1.0).
#[test]
fn the_dark_studio_is_no_pale_green() {
    let studio = |_, c| {
        if c < 10 {
            ycc(2.8, 3.1, 1.0)
        } else {
            green(80.0)
        }
    };
    let wall = wall(&frame(2000.0, studio), Response::Straight { black: 2.7 }).unwrap();

    assert!(near(wall.even, 1.0), "{}", wall.even);
    assert_eq!(wall.dark_spot, None);
}

#[test]
fn grey_in_green_light_is_no_screen() {
    let spill = |_, _| ycc(85.0, 105.0, 80.0);
    let wall = wall(&frame(2000.0, spill), Response::PLAIN).unwrap();

    assert_eq!(wall.screen, None);
}

#[test]
fn what_is_not_screen_is_not_measured() {
    // A person (grey, bright) in front of the wall, and a dark studio on the right.
    let wall = wall(
        &frame(2000.0, |r, c| match (r, c) {
            (10.., 10..=15) => grey(150.0),
            (_, 26..) => grey(3.0),
            _ => green(80.0),
        }),
        Response::PLAIN,
    )
    .unwrap();

    let at = |r: usize, c: usize| wall.stops[r * COLUMNS + c];
    assert_eq!(at(12, 12), None, "the person");
    assert_eq!(
        at(12, 9),
        None,
        "the cell beside the person holds some of both"
    );
    assert_eq!(at(0, 30), None, "the studio");
    assert!(at(0, 0).is_some());
    assert!(near(wall.even, 1.0), "{}", wall.even);
    assert_eq!(wall.profile[30], None);
}

#[test]
fn without_a_screen_the_whole_picture_counts() {
    let wall = wall(&frame(2000.0, |_, _| grey(60.0)), Response::PLAIN).unwrap();

    assert_eq!(wall.screen, None);
    assert!(wall.stops.iter().all(Option::is_some));
}

#[test]
fn slivers_of_screen_do_not_leave_nothing() {
    // Every third column green: no cell has only screen beside it.
    let wall = wall(
        &frame(
            2000.0,
            |_, c| if c % 3 == 0 { green(80.0) } else { grey(60.0) },
        ),
        Response::PLAIN,
    )
    .unwrap();

    assert_eq!(wall.screen, None);
}

#[test]
fn a_few_cells_of_screen_colour_are_no_wall() {
    // A bluish cable and blue glints on a table (Pixel 4, 11.12.2026): enough bluish cells, but
    // only one of them has screen on every side.
    let blue = |r: usize, c: usize| (r < 3 && c < 3) || (r + c) % 8 == 7;
    let wall = wall(
        &frame(2000.0, |r, c| {
            if blue(r, c) {
                ycc(15.0, 35.0, 90.0)
            } else {
                grey(60.0)
            }
        }),
        Response::PLAIN,
    )
    .unwrap();

    assert_eq!(wall.screen, None);
    assert!(wall.stops.iter().all(Option::is_some));
}

#[test]
fn black_gives_no_wall() {
    assert!(wall(&frame(2000.0, |_, _| grey(0.0)), Response::PLAIN).is_none());
}

#[test]
fn a_broken_frame_gives_no_wall() {
    let mut broken = frame(2000.0, |_, _| green(80.0));
    broken.cells.pop();
    assert!(wall(&broken, Response::PLAIN).is_none());

    let mut broken = frame(2000.0, |_, _| green(80.0));
    broken.cells[5] = f64::NAN;
    assert!(wall(&broken, Response::PLAIN).is_none());

    assert!(wall(&frame(0.0, |_, _| green(80.0)), Response::PLAIN).is_none());
    let empty = Frame {
        columns: 0,
        exposure: 1.0,
        cells: vec![],
    };
    assert!(wall(&empty, Response::PLAIN).is_none());
}

#[test]
fn the_spots_name_where_it_is_off() {
    let wall = wall(
        &frame(2000.0, |r, c| match (r, c) {
            (16.., ..=9) => green(40.0),
            (..=6, 23..) => green(130.0),
            _ => green(80.0),
        }),
        Response::PLAIN,
    )
    .unwrap();

    let (dark, bright) = (wall.dark_spot.unwrap(), wall.bright_spot.unwrap());
    assert_eq!((dark.row, dark.column), (2, 0), "bottom left");
    assert_eq!((bright.row, bright.column), (0, 2), "top right");
    assert!(near(dark.stops, -1.0) && near(bright.stops, 0.7));
}

#[test]
fn a_clipped_wall_says_so() {
    let wall = wall(
        &frame(2000.0, |_, c| green(if c < 16 { 252.0 } else { 120.0 })),
        Response::PLAIN,
    )
    .unwrap();

    assert!(near(wall.clipped, 0.5), "{}", wall.clipped);
}

#[test]
fn the_level_does_not_depend_on_the_exposure() {
    let bright = wall(&frame(2000.0, |_, _| green(80.0)), Response::PLAIN).unwrap();
    let dark = wall(&frame(1000.0, |_, _| green(40.0)), Response::PLAIN).unwrap();

    assert!(near(bright.level, dark.level));
}

#[test]
fn the_card_is_read_in_the_middle() {
    let on_wall = |light: f64, exposure: f64| {
        frame(exposure, move |r, c| match (r, c) {
            (8..=15, 11..=21) => grey(light),
            _ => green(80.0),
        })
    };
    let wall = wall(&frame(2000.0, |_, _| green(80.0)), Response::PLAIN).unwrap();
    // The wall's light is 0.299 * 24 + 0.587 * 80 + 0.114 * 28 = 57.3; the card is twice that.
    let level = card(&on_wall(114.6, 2000.0), Response::PLAIN).unwrap();
    assert!(near(wall.level - level, -1.0), "{}", wall.level - level);

    // The same card at half the exposure.
    let level = card(&on_wall(57.3, 1000.0), Response::PLAIN).unwrap();
    assert!(near(wall.level - level, -1.0));
}

#[test]
fn a_field_without_a_card_is_refused() {
    let full = |cell: [f64; 3]| frame(2000.0, move |_, _| cell);

    assert_eq!(
        card(&full(green(80.0)), Response::PLAIN),
        Err(CardFault::Screen)
    );
    assert_eq!(
        card(&full(grey(250.0)), Response::PLAIN),
        Err(CardFault::Range)
    );
    assert_eq!(
        card(&full(grey(0.5)), Response::PLAIN),
        Err(CardFault::Range)
    );
    let half = frame(2000.0, |_, c| grey(if c < 16 { 100.0 } else { 40.0 }));
    assert_eq!(card(&half, Response::PLAIN), Err(CardFault::Uneven));
    let mut broken = full(grey(80.0));
    broken.columns = 7;
    assert_eq!(card(&broken, Response::PLAIN), Err(CardFault::Frame));
}

#[test]
fn the_key_is_good_from_a_stop_below_to_the_same() {
    assert_eq!(key_state(-1.2), KeyState::Dark);
    assert_eq!(key_state(-1.04), KeyState::Good, "shows as -1.0");
    assert_eq!(key_state(-0.5), KeyState::Good);
    assert_eq!(key_state(0.04), KeyState::Good, "shows as 0.0");
    assert_eq!(key_state(0.2), KeyState::Bright);
}

#[test]
fn a_straight_camera_needs_no_correction() {
    let got = response(
        &frame(2000.0, |_, _| green(80.0)),
        &frame(1000.0, |_, _| green(40.0)),
    );

    assert!(
        matches!(got, Response::Straight { black } if near(black, 0.0)),
        "{got:?}"
    );
}

/// Measured on the Pixel 4 on 10.12.2026 at 7.46, 15, 30 and 60 ms: 4.92, 12.46, 27.63, 58.28.
#[test]
fn what_the_camera_cuts_off_the_bottom_is_put_back() {
    let camera = response(
        &frame(60.0, |_, _| grey(58.28)),
        &frame(30.0, |_, _| grey(27.63)),
    );
    assert!(
        matches!(camera, Response::Straight { black } if (2.0..4.0).contains(&black)),
        "{camera:?}"
    );

    // Two stops apart in truth; 2.22 as read.
    let uneven = frame(60.0, |_, c| grey(if c < 8 { 12.46 } else { 58.28 }));
    let wall = wall(&uneven, camera).unwrap();
    assert!((wall.low + 2.0).abs() < 0.05, "{}", wall.low);
}

/// The Pixel 4 gave 1.94 to 2.06 times the light for twice the exposure in 46 checks and up to 2.22
/// in 9 earlier ones, always with about 3 cut off (11.12.2026).
#[test]
fn an_exposure_that_is_not_quite_half_is_no_fault() {
    const CUT: f64 = 2.8;
    let check = |times: f64, light: fn(usize) -> f64| {
        response(
            &frame(2000.0, |_, c| grey(light(c) - CUT)),
            &frame(1000.0, |_, c| grey(light(c) / times - CUT)),
        )
    };

    for times in [1.94, 2.0, 2.22] {
        let dim = check(times, |c| 12.0 + c as f64);
        assert!(
            matches!(dim, Response::Straight { black } if (black - CUT).abs() < 0.1),
            "a dim picture, {times}: {dim:?}"
        );

        // All of one light: the cut cannot be told apart, but the camera is straight.
        let even = check(times, |_| 60.0);
        assert!(
            matches!(even, Response::Straight { .. }),
            "an even wall, {times}: {even:?}"
        );
    }
}

#[test]
fn a_mild_tone_curve_is_still_one() {
    let curve = |light: f64| 255.0 * (light / 255.0).powf(0.8);
    let light = |c: usize| 20.0 + 2.0 * c as f64;
    let got = response(
        &frame(2000.0, |_, c| grey(curve(light(c)))),
        &frame(1000.0, |_, c| grey(curve(light(c) / 2.0))),
    );

    assert!(
        matches!(got, Response::Bent { slope } if near(slope, 0.8)),
        "{got:?}"
    );
}

#[test]
fn a_tone_curve_is_taken_out() {
    // A camera that answers with a power of 0.7.
    let curve = |light: f64| 255.0 * (light / 255.0).powf(0.7);
    let got = response(
        &frame(2000.0, |_, _| grey(curve(80.0))),
        &frame(1000.0, |_, _| grey(curve(40.0))),
    );
    assert!(
        matches!(got, Response::Bent { slope } if near(slope, 0.7)),
        "{got:?}"
    );

    let uneven = frame(2000.0, |_, c| grey(curve(if c < 8 { 40.0 } else { 80.0 })));
    let wall = wall(&uneven, got).unwrap();
    assert!(near(wall.low, -1.0), "{}", wall.low);
}

#[test]
fn a_camera_that_works_on_the_picture_is_refused() {
    let same = response(
        &frame(2000.0, |_, _| green(80.0)),
        &frame(1000.0, |_, _| green(78.0)),
    );
    assert_eq!(same, Response::Useless, "it brightens the picture itself");

    let dark = response(
        &frame(2000.0, |_, _| green(4.0)),
        &frame(1000.0, |_, _| green(2.0)),
    );
    assert_eq!(dark, Response::Useless, "nothing to tell a ratio from");

    let one = frame(2000.0, |_, _| green(80.0));
    assert_eq!(
        response(&one, &one),
        Response::Useless,
        "the same exposure twice"
    );
}

#[test]
fn a_part_too_dark_to_measure_is_not_lost() {
    let corner = |dark: f64| {
        move |r: usize, c: usize| {
            if r > 15 && c < 11 {
                grey(dark)
            } else {
                green(80.0)
            }
        }
    };
    let found = wall(&frame(2000.0, corner(0.5)), Response::PLAIN).unwrap();
    let [unseen] = found.unseen[..] else {
        panic!("{:?}", found.unseen);
    };
    assert_eq!((unseen.row, unseen.column), (2, 0));
    assert!(near(unseen.stops, (1.5_f64 / green(80.0)[0]).log2()));
    assert!(!found.unsure, "five stops down: not the wall");

    // Grey enough to see: a thing that is not wall.
    let seen = wall(&frame(2000.0, corner(5.0)), Response::PLAIN).unwrap();
    assert!(seen.unseen.is_empty());

    // Without a screen all counts, the dark too.
    let grey_wall = frame(2000.0, |_, c| grey(if c < 8 { 0.0 } else { 60.0 }));
    let grey_wall = wall(&grey_wall, Response::PLAIN).unwrap();
    assert!(near(grey_wall.even, 0.75), "{}", grey_wall.even);
    assert!(near(grey_wall.low, (1.5_f64 / 60.0).log2()));
}

/// The camera aims at the brightest channel, and blue light has little of the sum: a blue wall
/// reads three times darker than a green one.
#[test]
fn an_even_blue_wall_beside_a_dark_studio_is_sure() {
    let blue = |_, c| {
        if c > 20 {
            grey(0.0)
        } else {
            ycc(10.0, 20.0, 61.0)
        }
    };
    let found = wall(&frame(2000.0, blue), Response::Straight { black: 2.7 }).unwrap();

    assert_eq!(found.screen, Some(Screen::Blue));
    assert!(!found.unsure, "{:?}", found.unseen);
}

/// Green reads a stop further above the darkest than blue, so a corner this far down may be wall.
#[test]
fn a_black_corner_of_a_dim_green_wall_is_unsure() {
    let dim = |r, c| {
        if r > 15 && c < 11 {
            grey(0.0)
        } else {
            green(40.0)
        }
    };
    let found = wall(&frame(2000.0, dim), Response::Straight { black: 2.7 }).unwrap();

    assert_eq!(found.screen, Some(Screen::Green));
    assert!(found.unsure, "{:?}", found.unseen);
}

#[test]
fn a_wall_is_good_from_nine_tenths_even() {
    assert!(is_even(0.9, false));
    assert!(!is_even(0.89, false));
    assert!(!is_even(1.0, true), "unsure is never good");
}

#[test]
fn a_hundredth_clipped_is_not_told() {
    assert!(!is_clipped(0.01));
    assert!(is_clipped(0.011));
    assert!(!is_clipped(0.0));
}

#[test]
fn a_third_of_a_stop_is_even() {
    // A little under and a little over a third of a stop (2^0.33, 2^0.34) from the middle.
    let edge = |light: f64| {
        wall(
            &frame(2000.0, |_, c| green(if c < 12 { light } else { 60.0 })),
            Response::PLAIN,
        )
        .unwrap()
        .even
    };

    assert!(near(edge(60.0 * 2.0_f64.powf(0.33)), 1.0), "inside");
    assert!(near(edge(60.0 * 2.0_f64.powf(0.34)), 0.625), "outside");
}

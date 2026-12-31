use super::Screen;
use tauri::{PhysicalPosition, PhysicalSize};

struct Desk;

impl Desk {
    fn screen(left: i32, wide: u32, high: u32, built_in: bool) -> Screen {
        Screen {
            place: PhysicalPosition::new(left, 0),
            size: PhysicalSize::new(wide, high),
            built_in,
        }
    }
}

#[test]
fn one_screen_keeps_the_slides_in_the_page() {
    let laptop = Desk::screen(0, 1920, 1080, true);
    assert_eq!(Screen::chosen(&[laptop], Some(laptop)), None);
    assert_eq!(Screen::chosen(&[], None), None);
}

#[test]
fn the_audience_never_gets_the_laptop() {
    let sharp = Desk::screen(0, 2880, 1800, true);
    let projector = Desk::screen(2880, 1280, 720, false);
    assert_eq!(Screen::chosen(&[sharp, projector], Some(sharp)), Some(1));
    // Not even when the app itself is on the projector.
    assert_eq!(
        Screen::chosen(&[projector, sharp], Some(projector)),
        Some(0)
    );
}

#[test]
fn of_two_monitors_the_bigger_one_then_the_other_one() {
    let small = Desk::screen(0, 1920, 1080, false);
    let big = Desk::screen(1920, 2560, 1440, false);
    assert_eq!(Screen::chosen(&[small, big], Some(big)), Some(1));
    let twin = Desk::screen(1920, 1920, 1080, false);
    assert_eq!(Screen::chosen(&[small, twin], Some(small)), Some(1));
    assert_eq!(Screen::chosen(&[small, twin], Some(twin)), Some(0));
}

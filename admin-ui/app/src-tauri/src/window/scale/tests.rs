use super::*;

#[test]
fn a_zoom_goes_up_and_down_and_back_on_top_of_the_systems() {
    let start = Scale {
        system: 1.5,
        own: 1.0,
    };
    let nearer = start.stepped(Zoom::In);
    assert!((nearer.factor() - 1.65).abs() < 1e-9);
    assert_eq!(nearer.stepped(Zoom::Out), start);
    assert_eq!(
        nearer.stepped(Zoom::In).stepped(Zoom::Reset).own.to_bits(),
        1.0_f64.to_bits()
    );
    let far = (0..30).fold(start, |now, _| now.stepped(Zoom::Out));
    assert_eq!(far.own.to_bits(), 0.5_f64.to_bits());
}

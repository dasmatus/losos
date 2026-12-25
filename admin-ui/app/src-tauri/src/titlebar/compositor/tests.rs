use super::*;

#[test]
fn only_what_the_compositor_can_do_is_offered() {
    let list = |able: &[WmCapabilities]| -> Vec<u8> {
        able.iter()
            .flat_map(|able| u32::from(*able).to_ne_bytes())
            .collect()
    };
    let mut said = Compositor::default();
    said.can(&list(&[
        WmCapabilities::Fullscreen,
        WmCapabilities::Maximize,
    ]));
    assert!(said.maximize && !said.minimize && said.buttons);
    said.can(&[]);
    assert!(!said.maximize);
}

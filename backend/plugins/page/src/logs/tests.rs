use super::*;
use crate::i18n::Locale;

fn filter() -> Filter {
    Filter {
        unit: "lososd".to_string(),
        priority: 6,
        span: "boot".to_string(),
        text: "a b&c".to_string(),
        follow: false,
    }
}

#[test]
fn the_filter_is_a_query_string() {
    assert_eq!(
        filter().query(),
        "unit=lososd&priority=6&span=boot&q=a%20b%26c"
    );
}

#[test]
fn lines_are_drawn_with_their_day_and_their_text_escaped() {
    let m = Messages::from_pairs(Locale::En, &[("logs.level.3", "error")]);
    let lines = [
        Line {
            date: "2026-10-28".into(),
            time: "23:59:59".into(),
            stamp: "2026-10-28T23:59:59+01:00".into(),
            unit: "lososd.service".into(),
            pid: Some(7),
            priority: 3,
            message: "<script>x</script>".into(),
        },
        Line {
            date: "2026-10-29".into(),
            time: "00:00:01".into(),
            unit: "nginx.service".into(),
            priority: 6,
            ..Line::default()
        },
    ];
    let f = filter();
    let html = pane(&Pane {
        m: &m,
        filter: &f,
        sources: &[],
        lines: &lines,
        older: Some("s=1;i=2"),
        lososd_down: true,
        error: None,
    })
    .into_string();
    assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
    assert!(!html.contains("<script>"));
    assert_eq!(html.matches("data-slot=\"log-day\"").count(), 2);
    assert!(html.contains("lososd.service[7]"));
    assert!(html.contains(">lososd<"));
    assert!(html.contains("before=s%3D1%3Bi%3D2"));
    assert!(html.contains("unit=lososd&amp;priority=6&amp;span=boot"));
    assert!(html.contains("role=\"alert\""));
}

#[test]
fn a_unit_asked_for_by_name_is_on_the_list() {
    let m = Messages::from_pairs(Locale::En, &[]);
    let mut f = filter();
    f.unit = "systemd-networkd.service".into();
    let html = pane(&Pane {
        m: &m,
        filter: &f,
        sources: &[Source {
            id: "lososd".into(),
            label: "lososd".into(),
        }],
        lines: &[],
        older: None,
        lososd_down: false,
        error: None,
    })
    .into_string();
    assert!(html.contains("value=\"systemd-networkd.service\" selected>"));
    assert!(html.contains("data-slot=\"empty\""));
}

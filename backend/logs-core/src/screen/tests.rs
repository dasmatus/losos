use std::string::{String, ToString};
use std::vec;

use losos_page::i18n::{Locale, Messages};
use losos_page::logs::{Filter, Line};
use losos_page::shell::Assets;
use serde_json::json;

use super::{Look, Screen, Shown};
use crate::answer::Answer;
use crate::asked::Asked;
use crate::caller::Caller;

impl Screen {
    fn of(query: &str) -> Screen {
        let words = [
            ("logs.badFilter", "No such filter."),
            ("logs.error", "{message}"),
        ];
        let messages = Messages::from_pairs(Locale::En, &words);
        Screen::new(Look::read("", "en", query), messages, Assets::default())
    }

    /// The lines for whoever holds the spare key.
    fn drawn(&self, lososd: &Answer, follow: bool, shown: &Shown) -> String {
        let asked = Asked::read(&Caller::Spare, lososd, None, self.messages());
        let filter = Filter::build()
            .unit("lososd".to_string())
            .priority(6)
            .span("boot".to_string())
            .text(String::new())
            .follow(follow)
            .done();
        let ids = vec!["lososd".to_string()];
        self.lines(&asked, false, &filter, ids, shown).into_string()
    }
}

#[test]
fn the_browsers_choice_of_language_comes_first() {
    let look = Look::read("lang=sk", "de", "");
    assert_eq!(look.locale(), Locale::Sk);
    assert_eq!(look.here(), "/basic/settings/logs");
    let look = Look::read("", "de", "unit=lososd");
    assert_eq!(look.locale(), Locale::De);
    assert_eq!(look.here(), "/basic/settings/logs?unit=lososd");
}

#[test]
fn the_form_comes_back_to_the_page_it_was_sent_from() {
    let form = Screen::of("").at("/basic/settings/logs?unit=nginx".to_string());
    let form = form.sign_in(false, true).into_string();
    assert!(form.contains("unit=nginx"));
    assert!(!form.contains("/basic/sign-in?next="));
    let form = Screen::of("").sign_in(true, false).into_string();
    assert!(form.contains("/basic/sign-in?next="));
}

#[test]
fn the_page_asks_again_only_while_it_follows() {
    let screen = Screen::of("");
    let drawn = |follow| screen.drawn(&Answer::Down, follow, &Shown::default());
    assert!(drawn(true).contains("http-equiv=\"refresh\""));
    assert!(!drawn(false).contains("http-equiv=\"refresh\""));
}

#[test]
fn lososds_stylesheet_is_asked_for_only_while_it_answers() {
    let screen = Screen::of("");
    let drawn = |lososd| screen.drawn(&lososd, false, &Shown::default());
    let me = Answer::Json(json!({ "spareKey": true, "admin": true }));
    assert!(drawn(me).contains("/basic/counts.css?lang=en"));
    assert!(!drawn(Answer::Down).contains("/basic/counts.css"));
}

#[test]
fn a_bad_filter_is_said_beside_the_lines() {
    let screen = Screen::of("");
    let line = Line::build()
        .date("2026-12-25".to_string())
        .time("08:00:00".to_string())
        .stamp("2026-12-25T08:00:00+01:00".to_string())
        .unit("lososd.service".to_string())
        .pid(None)
        .priority(6)
        .message("up".to_string())
        .done();
    let older = Some("s=1".to_string());
    let shown = screen.bad_filter().with_lines(vec![line], older);
    let page = screen.drawn(&Answer::Down, false, &shown);
    assert!(page.contains("No such filter."));
    assert!(page.contains("before=s%3D1"));
}

#[test]
fn someone_who_is_no_administrator_sees_no_lines() {
    let screen = Screen::of("");
    let eva = Caller::Person {
        name: "eva".to_string(),
        groups: String::new(),
    };
    let asked = Asked::read(&eva, &Answer::Down, None, screen.messages());
    let page = screen.denied(&asked, false).into_string();
    assert!(!page.contains("data-pane=\"logs\""));
}

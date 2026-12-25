//! An answer that drifts from the shape asked for.

use alloc::vec;

use losos_widget::WidgetFile;

use super::Given;
use crate::builder::{Fault, Kind};

#[test]
fn an_answer_that_drifts_from_the_shape_is_read_where_its_meaning_is_plain() {
    // Cut off by the token limit: the block is kept to where it stops.
    let a = Given::answer("```html\n<p>half", Kind::Widget);
    assert_eq!(*a.files(), vec![WidgetFile::entry("<p>half")]);
    // Named blocks, and a name given twice.
    let a = Given::answer(
        "File: index.html\n```html\n<b>1</b>\n```\nFile: `style.css`\n```css\nb{}\n```\n```html\n<b>2</b>\n```",
        Kind::Widget,
    );
    assert_eq!(a.files().len(), 2);
    assert_eq!(a.files()[0], WidgetFile::entry("<b>2</b>"));
    assert_eq!(*a.files()[1].name(), "style.css");
    // A fence of another language is not the widget.
    assert_eq!(
        *Given::answer("```python\nprint()\n```", Kind::Widget).files(),
        vec![]
    );
    // An app in a fence of plain JavaScript, or one with no language.
    assert_eq!(
        *Given::answer("```javascript\nfunction App(){}\n```", Kind::App).files()[0].name(),
        Kind::App.source_file()
    );
    assert_eq!(
        *Given::answer("```\nfunction App(){}\n```", Kind::App).files()[0].name(),
        Kind::App.source_file()
    );
    // The shape the builder once asked for.
    let a = Given::answer(
        "<file name='index.html'>\n```html\n<b>1</b>\n```\n</file>\n<summary>Old.</summary>",
        Kind::Widget,
    );
    assert_eq!(*a.files(), vec![WidgetFile::entry("<b>1</b>")]);
    assert_eq!(a.summary().as_deref(), Some("Old."));
    assert_eq!(
        *Given::answer("I cannot help with that.", Kind::App).files(),
        vec![]
    );
    assert_eq!(
        Given::answer("I cannot help with that.", Kind::App).app(),
        Err(Fault::NoApp)
    );
}

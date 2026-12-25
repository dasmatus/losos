use super::{Deserialize, Error, Refusal};
use losos_graph::{Call, Payload};
use percent_encoding::percent_decode_str;

/// The arguments of a field, read back out of the call it became.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Given<'call>(&'call Call);

impl Given<'_> {
    /// The argument in the path's `{name}`.
    pub(super) fn path(&self, name: &str) -> String {
        let path = self.0.target().split('?').next().unwrap_or_default();
        let slots = self.0.pattern().split('/').zip(path.split('/'));
        let found = slots.filter(|(slot, _)| slot.trim_matches(['{', '}']) == name);
        found.last().map_or_default(|(_, filled)| {
            percent_decode_str(filled).decode_utf8_lossy().into_owned()
        })
    }

    /// The `{id}` of the path.
    pub(super) fn id(&self) -> Result<i64, Refusal> {
        let id = self.path("id").parse();
        id.map_err(|_| Refusal::Store(Error::NotFound))
    }

    /// An argument of the query string.
    pub(super) fn query(&self, name: &str) -> Option<String> {
        let (_, query) = self.0.target().split_once('?')?;
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    }

    /// Which page of a list, counted from 0.
    pub(super) fn page(&self) -> usize {
        let page = self.query("page").and_then(|page| page.parse().ok());
        page.unwrap_or(0).min(10_000)
    }

    /// The `input`.
    pub(super) fn input<T: for<'de> Deserialize<'de>>(&self) -> Result<T, Refusal> {
        let Payload::Json(input) = self.0.payload() else {
            return Err(Refusal::Store(Error::Invalid("input is needed".into())));
        };
        T::deserialize(input).map_err(|why| Refusal::Store(Error::Invalid(why.to_string())))
    }
}

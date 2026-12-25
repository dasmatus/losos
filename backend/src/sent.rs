//! What a request body asks for when its null keys count as left out. The
//! rule is `losos-documents-core`'s; here it reads lososd's own bodies.

pub(crate) use losos_documents_core::sent::Sent;

#[cfg(test)]
mod tests;

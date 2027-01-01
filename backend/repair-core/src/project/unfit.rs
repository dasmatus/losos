//! Why a project's file is not used.

/// What in the file rules it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Unfit {
    #[error("it does not run the same image")]
    OtherImage,
    #[error("it asks for more rights than a service here can have")]
    Rights,
    #[error("it holds something that could get around the box's protections")]
    Bypass,
    #[error("it needs a file that is not in it")]
    File,
    #[error("it is not written the way Compose files are")]
    Shape,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("lua error: {0}")]
    Lua(#[from] mlua::Error),

    #[error("api module `{0}` is already registered")]
    DuplicateModule(String),

    #[error("toc.xml: {0}")]
    Toc(String),

    #[error("addon file not found: {0}")]
    MissingFile(String),
}

pub type Result<T> = std::result::Result<T, Error>;

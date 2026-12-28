//! The box's side: starts the real agents for the edge.

mod agent;
mod door;
mod env;
mod env_exec;
mod env_file;
mod leftovers;
mod locks;
mod session;
mod settings;

use std::io;

use anyhow::Context as _;
use rustix::fs::{open, Mode, OFlags};
use rustix::process::{getpid, set_child_subreaper};

use door::Door;
use session::Session;
use settings::Settings;

/// Listens for the edge's door, and gives each of its sessions a process.
pub struct Worker;

impl Worker {
    /// Listen for ever, or be the process of one session: the word
    /// `session`, with its connection as standard input.
    ///
    /// # Errors
    /// The settings are wrong, or the port is taken.
    pub fn run(word: Option<&str>) -> anyhow::Result<()> {
        let settings = Settings::read()?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        if word != Some("session") {
            return runtime.block_on(Door::listen(settings));
        }
        // Whatever an agent leaves behind becomes a child of this process,
        // which can then end it.
        set_child_subreaper(Some(getpid())).context("looking after the agent")?;
        let connection = Self::connection().context("taking over the connection")?;
        runtime.block_on(async {
            let connection = tokio::net::TcpStream::from_std(connection)?;
            connection.set_nodelay(true)?;
            Session::run(connection, &settings).await
        })
    }

    /// The connection, no longer as standard input: it has to close when
    /// this process lets go of it.
    fn connection() -> io::Result<std::net::TcpStream> {
        let connection = rustix::io::fcntl_dupfd_cloexec(rustix::stdio::stdin(), 3)?;
        let nothing = open("/dev/null", OFlags::RDWR | OFlags::CLOEXEC, Mode::empty())?;
        rustix::stdio::dup2_stdin(&nothing)?;
        let connection = std::net::TcpStream::from(connection);
        connection.set_nonblocking(true)?;
        Ok(connection)
    }
}

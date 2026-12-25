//! What runs T3 Code's agents in a machine on a box.

use losos_t3_agent::Worker;

fn main() -> anyhow::Result<()> {
    Worker::run(std::env::args().nth(1).as_deref())
}

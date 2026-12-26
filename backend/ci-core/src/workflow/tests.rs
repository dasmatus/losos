//! Tests of `workflow`, over workflows written in YAML.

mod matrix;
mod planning;
mod reading;

use super::{Event, Workflow};
use alloc::string::String;

/// What the tests read and push.
struct Fixture;

impl Fixture {
    /// The workflow in `text`, or why it is refused.
    fn parse(file: &str, text: &str) -> Result<Workflow, String> {
        Workflow::from_document(file, serde_yaml::from_str(text).unwrap())
    }

    /// A push of `git_ref`.
    fn push(git_ref: &str) -> Event {
        Event::Push {
            r#ref: git_ref.into(),
            before: "0".repeat(40),
            after: "a".repeat(40),
            pusher: "matus".into(),
        }
    }

    /// A workflow with needs, a matrix and an `if`.
    fn ci() -> &'static str {
        r#"
name: CI
on:
  push:
    branches: [main, 'release/**']
  pull_request:
  workflow_dispatch:
env:
  GREETING: hello
jobs:
  build:
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.v.outputs.version }}
    steps:
      - uses: actions/checkout@v4
      - id: v
        run: echo "version=1.2" >> "$GITHUB_OUTPUT"
  test:
    needs: build
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, self-hosted]
        node: [18, 20]
        exclude:
          - os: self-hosted
            node: 18
        include:
          - node: 20
            experimental: true
          - os: windows-latest
            node: 22
    steps:
      - run: echo ${{ matrix.node }}
  deploy:
    needs: [build, test]
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - run: echo ${{ needs.build.outputs.version }}
"#
    }
}

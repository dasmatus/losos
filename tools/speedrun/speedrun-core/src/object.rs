use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use crate::error::{Error, Result};
use crate::hash::ObjectId;

/// One tree entry. `mode` carries the git-style type bits:
/// `0o100644`/`0o100755` for files, `0o120000` for a symlink (whose
/// blob is the target text) and `0o040000` for a subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    pub name: String,
    pub mode: u32,
    pub id: ObjectId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub tree: ObjectId,
    pub parents: Vec<ObjectId>,
    pub message: String,
    pub author: String,
    /// Seconds since the epoch. Supplied by the caller so the core
    /// stays clock-free — and so tests are reproducible.
    pub time: i64,
    /// For a commit that came from git: the git commit object's bytes
    /// after its `tree` and `parent` lines (author, committer, any
    /// other header such as `encoding` or `gpgsig`, then the message),
    /// verbatim. With it the commit exports back to the very same git
    /// object, SHA-1 and signature included; `message`, `author` and
    /// `time` are then a readable copy of what these bytes say.
    /// Encoded as an optional trailing field, so a commit without it
    /// encodes exactly as before and keeps its id.
    pub git: Option<Vec<u8>>,
}

/// An annotated git tag. `target` is the speedrun id of what the tag
/// points at (a commit, a tree, a blob or another tag); `raw` is the
/// git tag object's bytes after its `object` line (`type`, `tag`,
/// `tagger`, the message and any signature), verbatim, so it exports
/// back to the same tag object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub target: ObjectId,
    pub raw: Vec<u8>,
}

impl Tag {
    /// The `type` line of the raw bytes: what kind of git object the
    /// tag points at.
    pub fn target_kind(&self) -> Option<&str> {
        let text = core::str::from_utf8(&self.raw).ok()?;
        text.lines()
            .take_while(|l| !l.is_empty())
            .find_map(|l| l.strip_prefix("type "))
    }
}

/// The four object kinds. Encoding is deterministic binary: a tag
/// byte, then fields length-prefixed big-endian. The same tree built
/// from the same files encodes to the same bytes on every machine,
/// which is what makes ids comparable across hosts in the first place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    /// Raw file bytes, one chunk of a blob.
    Chunk(Vec<u8>),
    /// A file: its chunk ids, in order.
    Blob(Vec<ObjectId>),
    /// A directory: entries sorted by name.
    Tree(Vec<TreeEntry>),
    /// A snapshot (auto-committed by the CLI) or a merge commit.
    Commit(Commit),
    /// An annotated tag imported from git.
    Tag(Tag),
}

pub const MODE_FILE: u32 = 0o100644;
pub const MODE_EXEC: u32 = 0o100755;
pub const MODE_SYMLINK: u32 = 0o120000;
pub const MODE_DIR: u32 = 0o040000;
/// A gitlink (submodule) entry: `id` is not a speedrun object but
/// the referenced commit's SHA-1, zero-padded (see ObjectId helpers
/// in hash.rs). Exported back to git verbatim; checked out as an
/// empty directory, exactly like an uninitialised submodule.
pub const MODE_GITLINK: u32 = 0o160000;

impl Object {
    pub fn kind(&self) -> &'static str {
        match self {
            Object::Chunk(_) => "chunk",
            Object::Blob(_) => "blob",
            Object::Tree(_) => "tree",
            Object::Commit(_) => "commit",
            Object::Tag(_) => "tag",
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.encoded_len());
        self.encode_into(&mut out);
        out
    }

    pub fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            Object::Chunk(bytes) => {
                out.push(b'C');
                out.extend_from_slice(bytes);
            }
            Object::Blob(chunks) => {
                out.push(b'B');
                put_u32(out, chunks.len() as u32);
                for c in chunks {
                    out.extend_from_slice(&c.0);
                }
            }
            Object::Tree(entries) => {
                out.push(b'T');
                put_u32(out, entries.len() as u32);
                for e in entries {
                    put_u32(out, e.mode);
                    put_u32(out, e.name.len() as u32);
                    out.extend_from_slice(e.name.as_bytes());
                    out.extend_from_slice(&e.id.0);
                }
            }
            Object::Commit(c) => {
                out.push(b'M');
                out.extend_from_slice(&c.tree.0);
                put_u32(out, c.parents.len() as u32);
                for p in &c.parents {
                    out.extend_from_slice(&p.0);
                }
                out.extend_from_slice(&c.time.to_be_bytes());
                put_len_str(out, &c.author);
                put_len_str(out, &c.message);
                if let Some(git) = &c.git {
                    put_u32(out, git.len() as u32);
                    out.extend_from_slice(git);
                }
            }
            Object::Tag(t) => {
                out.push(b'A');
                out.extend_from_slice(&t.target.0);
                out.extend_from_slice(&t.raw);
            }
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let (tag, rest) = bytes.split_first().ok_or(Error::Corrupt("empty object"))?;
        let mut cur = Cursor { buf: rest, pos: 0 };
        let obj = match tag {
            b'C' => Object::Chunk(rest.to_vec()),
            b'B' => {
                let n = cur.u32()? as usize;
                let mut chunks = Vec::with_capacity(n);
                for _ in 0..n {
                    chunks.push(cur.take_id()?);
                }
                Object::Blob(chunks)
            }
            b'T' => {
                let n = cur.u32()? as usize;
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let mode = cur.u32()?;
                    let name = cur.string()?;
                    let mut raw = [0u8; 32];
                    raw.copy_from_slice(cur.take(32)?);
                    entries.push(TreeEntry {
                        name,
                        mode,
                        id: ObjectId(raw),
                    });
                }
                Object::Tree(entries)
            }
            b'M' => {
                let mut raw = [0u8; 32];
                raw.copy_from_slice(cur.take(32)?);
                let tree = ObjectId(raw);
                let n = cur.u32()? as usize;
                let mut parents = Vec::with_capacity(n);
                for _ in 0..n {
                    let mut p = [0u8; 32];
                    p.copy_from_slice(cur.take(32)?);
                    parents.push(ObjectId(p));
                }
                let time = i64::from_be_bytes(
                    cur.take(8)?
                        .try_into()
                        .map_err(|_| Error::Corrupt("bad commit time"))?,
                );
                let author = cur.string()?;
                let message = cur.string()?;
                let git = if cur.pos < rest.len() {
                    let n = cur.u32()? as usize;
                    Some(cur.take(n)?.to_vec())
                } else {
                    None
                };
                Object::Commit(Commit {
                    tree,
                    parents,
                    message,
                    author,
                    time,
                    git,
                })
            }
            b'A' => {
                let target = cur.take_id()?;
                let raw = rest[cur.pos..].to_vec();
                cur.pos = rest.len();
                Object::Tag(Tag { target, raw })
            }
            _ => return Err(Error::Corrupt("unknown object tag")),
        };
        if cur.pos != rest.len() && !matches!(obj, Object::Chunk(_)) {
            return Err(Error::Corrupt("trailing bytes in object"));
        }
        Ok(obj)
    }

    /// Bytes `encode` would produce, computed arithmetically: for
    /// counting transferred/stored bytes without allocating the
    /// encoded buffer just to measure it.
    pub fn encoded_len(&self) -> usize {
        match self {
            Object::Chunk(bytes) => 1 + bytes.len(),
            Object::Blob(chunks) => 5 + 32 * chunks.len(),
            Object::Tree(entries) => {
                5 + entries.iter().map(|e| 8 + e.name.len() + 32).sum::<usize>()
            }
            Object::Commit(c) => {
                1 + 32
                    + 4
                    + 32 * c.parents.len()
                    + 8
                    + 4
                    + c.author.len()
                    + 4
                    + c.message.len()
                    + c.git.as_ref().map_or(0, |g| 4 + g.len())
            }
            Object::Tag(t) => 1 + 32 + t.raw.len(),
        }
    }

    pub fn id(&self) -> ObjectId {
        // Chunks are the hot path (every chunk of every file): hash
        // tag+bytes in place instead of building the encoded buffer
        // just to hash it.
        if let Object::Chunk(bytes) = self {
            let mut hasher = blake3::Hasher::new();
            hasher.update(b"C");
            hasher.update(bytes);
            return ObjectId(*hasher.finalize().as_bytes());
        }
        ObjectId::from_bytes(&self.encode())
    }
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn put_len_str(out: &mut Vec<u8>, s: &str) {
    put_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.buf.len() - self.pos < n {
            return Err(Error::Corrupt("truncated object"));
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(
            self.take(4)?
                .try_into()
                .map_err(|_| Error::Corrupt("bad u32"))?,
        ))
    }

    fn take_id(&mut self) -> Result<ObjectId> {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(self.take(32)?);
        Ok(ObjectId(raw))
    }

    fn string(&mut self) -> Result<String> {
        let n = self.u32()? as usize;
        let raw = self.take(n)?;
        let s = core::str::from_utf8(raw).map_err(|_| Error::Corrupt("invalid utf-8"))?;
        Ok(s.to_string())
    }
}

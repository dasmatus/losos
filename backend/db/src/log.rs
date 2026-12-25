//! SQLite's write-ahead log, read as bytes. Folding it into a copy of its
//! file needs no engine, so a file the engine cannot read is copied too.
//! The layout: <https://www.sqlite.org/fileformat2.html#walformat>.

use crate::Result;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::os::unix::fs::FileExt as _;

/// The running sum that tells a whole frame from a torn or an older one.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Sum {
    first: u32,
    second: u32,
}

impl Sum {
    fn add(&mut self, bytes: &[u8], big: bool) {
        for pair in bytes.as_chunks::<8>().0 {
            let (left, right) = pair.split_at(4);
            let left = Word::read(left, big);
            let right = Word::read(right, big);
            self.first = self.first.wrapping_add(left).wrapping_add(self.second);
            self.second = self.second.wrapping_add(right).wrapping_add(self.first);
        }
    }
}

/// A number of four bytes.
struct Word;

impl Word {
    fn read(bytes: &[u8], big: bool) -> u32 {
        let word = bytes.first_chunk::<4>().copied().unwrap_or_default();
        if big {
            u32::from_be_bytes(word)
        } else {
            u32::from_le_bytes(word)
        }
    }

    /// The word at place `index`, as headers store them.
    fn at(bytes: &[u8], index: usize) -> u32 {
        Self::read(bytes.get(index * 4..).unwrap_or_default(), true)
    }
}

/// A log whose header is whole.
struct Log {
    page: usize,
    salt: (u32, u32),
    sum: Sum,
    big: bool,
}

/// What the log's finished transactions leave.
#[derive(Default)]
struct Finished {
    /// Page number to the place of its newest bytes in the log.
    pages: BTreeMap<u32, u64>,
    /// How many pages the file has afterwards.
    size: u32,
}

/// Folding a log into the file it belongs to.
pub(crate) struct Fold;

impl Fold {
    /// Write into `tables` every page of a finished transaction in `log`.
    /// A torn or unfinished end of the log is left out, as SQLite does.
    pub(crate) fn into(tables: &File, log: &File) -> Result<()> {
        let mut bytes = BufReader::new(log);
        let Some(mut header) = Log::begin(&mut bytes)? else {
            return Ok(());
        };
        let finished = header.finished(&mut bytes)?;
        if finished.size == 0 {
            return Ok(());
        }
        let mut page = vec![0; header.page];
        let size = u64::try_from(header.page).unwrap_or_default();
        for (number, place) in &finished.pages {
            log.read_exact_at(&mut page, *place)?;
            tables.write_all_at(&page, u64::from(number - 1) * size)?;
        }
        Ok(tables.set_len(u64::from(finished.size) * size)?)
    }
}

impl Log {
    /// The header, or nothing when the log is empty or its header is torn:
    /// then no transaction in it was ever finished.
    fn begin(bytes: &mut impl Read) -> Result<Option<Self>> {
        let mut header = [0; 32];
        if !Self::fill(bytes, &mut header)? {
            return Ok(None);
        }
        let (kind, page) = (Word::at(&header, 0), Word::at(&header, 2));
        let page = usize::try_from(page).unwrap_or_default();
        let known = kind & !1 == 0x377f_0682 && page.is_power_of_two();
        if !known || !(512..=65_536).contains(&page) {
            return Ok(None);
        }
        let big = kind & 1 == 1;
        let mut sum = Sum {
            first: 0,
            second: 0,
        };
        sum.add(&header[..24], big);
        let whole = sum.first == Word::at(&header, 6) && sum.second == Word::at(&header, 7);
        let salt = (Word::at(&header, 4), Word::at(&header, 5));
        Ok(whole.then_some(Self {
            page,
            salt,
            sum,
            big,
        }))
    }

    /// Read frames up to the first that is torn or older than the header.
    fn finished(&mut self, bytes: &mut impl Read) -> Result<Finished> {
        let mut done = Finished::default();
        let mut open = BTreeMap::new();
        let mut frame = [0; 24];
        let mut page = vec![0; self.page];
        let step = u64::try_from(24 + self.page).unwrap_or_default();
        let mut place = 32 + 24;
        while Self::fill(bytes, &mut frame)? && Self::fill(bytes, &mut page)? {
            self.sum.add(&frame[..8], self.big);
            self.sum.add(&page, self.big);
            let sum = Sum {
                first: Word::at(&frame, 4),
                second: Word::at(&frame, 5),
            };
            let salt = (Word::at(&frame, 2), Word::at(&frame, 3));
            let (number, size) = (Word::at(&frame, 0), Word::at(&frame, 1));
            if sum != self.sum || salt != self.salt || number == 0 {
                break;
            }
            open.insert(number, place);
            place += step;
            if size > 0 {
                done.size = size;
                done.pages.append(&mut open);
            }
        }
        done.pages.retain(|number, _| *number <= done.size);
        Ok(done)
    }

    /// Fill `into`, or say that the bytes ran out first.
    fn fill(bytes: &mut impl Read, into: &mut [u8]) -> Result<bool> {
        match bytes.read_exact(into) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
            Err(error) => Err(error.into()),
        }
    }
}

//! What reading one file for the index may take.

/// The bounds of one read, in bytes unless a variant says otherwise.
#[derive(Clone, Copy, Debug)]
pub enum ReadLimit {
    /// Seconds `pdftotext` gets.
    PdfSeconds = 20,
    /// Slides read from one presentation.
    Slides = 500,
    /// Read from a file of unknown kind to see whether it is text.
    Sniff = 8192,
    /// Text kept per file. A search finds a word in the first megabyte of a
    /// document; the rest would only grow the index.
    Text = 1 << 20,
    /// Read from a plain text file.
    Plain = 4 << 20,
    /// Decompressed bytes read from one member of a zip.
    Member = 32 << 20,
    /// Office documents and PDFs bigger than this are not opened at all.
    Document = 64 << 20,
}

//! The catalogue's rows: each template's slug, name, summary, region, family
//! and the file checked in beside this one.

use super::{Family, Template};

/// The fields of one row, in [`super::Entry`] order.
pub(super) type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Family,
    &'static str,
);

impl Template {
    /// This template's row.
    pub(super) fn row(self) -> Row {
        use Family::{Academic, Company, Letters};
        match self {
            Template::Din5008FormB => ("din-5008-form-b", "Letter, DIN 5008 Form B", "German business letter with the address window 45 mm down, fold and hole marks.", "Germany", Letters, include_str!("din-5008-form-b.tmplt")),
            Template::Din5008FormA => ("din-5008-form-a", "Letter, DIN 5008 Form A", "German business letter with the short 27 mm letterhead and the raised address window.", "Germany", Letters, include_str!("din-5008-form-a.tmplt")),
            Template::OenormA1080 => ("oenorm-a-1080", "Letter, ÖNORM A 1080", "Austrian business letter: place and date on the right, subject without a label.", "Austria", Letters, include_str!("oenorm-a-1080.tmplt")),
            Template::Stn016910Letter => ("stn-01-6910-letter", "Úradný list, STN 01 6910", "Slovak official or business letter with the reference line at 5, 9 and 13.5 cm.", "Slovakia", Letters, include_str!("stn-01-6910-letter.tmplt")),
            Template::Stn016910Application => ("stn-01-6910-application", "Žiadosť občana, STN 01 6910", "Slovak letter from a person to an office: sender at the top, subject, signature.", "Slovakia", Letters, include_str!("stn-01-6910-application.tmplt")),
            Template::Csn016910Letter => ("csn-01-6910-letter", "Obchodní dopis, ČSN 01 6910", "Czech business letter with equal 25 mm margins and block layout.", "Czechia", Letters, include_str!("csn-01-6910-letter.tmplt")),
            Template::UsBlockLetter => ("us-block-letter", "Business letter, block format", "US Letter, one-inch margins, everything flush left, room to sign.", "United States", Letters, include_str!("us-block-letter.tmplt")),
            Template::UsMemo => ("us-memo", "Memo", "US office memo with To, From, Date and Subject lines.", "United States", Letters, include_str!("us-memo.tmplt")),
            Template::UkBusinessLetter => ("uk-business-letter", "Business letter, UK", "A4, fully blocked, open punctuation and the long date.", "United Kingdom", Letters, include_str!("uk-business-letter.tmplt")),
            Template::StnIso7144Thesis => ("stn-iso-7144-thesis", "Záverečná práca, STN ISO 7144", "Slovak thesis: title page, numbered chapters, 1.5 spacing, STN ISO 690 references.", "Slovakia", Academic, include_str!("stn-iso-7144-thesis.tmplt")),
            Template::CsnIso7144Thesis => ("csn-iso-7144-thesis", "Závěrečná práce, ČSN ISO 7144", "Czech thesis: 35 mm binding margin, numbered chapters, ČSN ISO 690 references.", "Czechia", Academic, include_str!("csn-iso-7144-thesis.tmplt")),
            Template::Apa7Student => ("apa-7-student", "Student paper, APA 7", "US Letter, double spaced, page number top right, APA references.", "United States", Academic, include_str!("apa-7-student.tmplt")),
            Template::Mla9Paper => ("mla-9-paper", "Paper, MLA 9", "US Letter, double spaced, surname and page top right, works cited.", "United States", Academic, include_str!("mla-9-paper.tmplt")),
            Template::SkFaktura => ("sk-faktura", "Faktúra", "Slovak VAT invoice with every item § 74 of the VAT act asks for, and the register entry.", "Slovakia", Company, include_str!("sk-faktura.tmplt")),
            Template::CzFaktura => ("cz-faktura", "Faktura – daňový doklad", "Czech tax document with the items of § 29 of the VAT act and the register entry.", "Czechia", Company, include_str!("cz-faktura.tmplt")),
            Template::DeRechnung => ("de-rechnung", "Rechnung", "German invoice with the details § 14 (4) UStG requires and the GmbH footer.", "Germany", Company, include_str!("de-rechnung.tmplt")),
            Template::AtRechnung => ("at-rechnung", "Rechnung, Österreich", "Austrian invoice over 400 euros after § 11 UStG, with the company register footer.", "Austria", Company, include_str!("at-rechnung.tmplt")),
            Template::UkVatInvoice => ("uk-vat-invoice", "VAT invoice, UK", "Full UK VAT invoice with the particulars HMRC lists and the company details.", "United Kingdom", Company, include_str!("uk-vat-invoice.tmplt")),
            Template::UsInvoice => ("us-invoice", "Invoice, US", "US Letter invoice with terms, due date and sales tax on its own line.", "United States", Company, include_str!("us-invoice.tmplt")),
            Template::DeGmbhGeschaeftsbrief => ("de-gmbh-geschaeftsbrief", "Geschäftsbrief einer GmbH", "DIN 5008 letter with the seat, register court, HRB number and managing directors.", "Germany", Company, include_str!("de-gmbh-geschaeftsbrief.tmplt")),
            Template::AtGeschaeftsbrief => ("at-geschaeftsbrief", "Geschäftsbrief, Österreich", "ÖNORM A 1080 letter with the seat, Firmenbuch number and court.", "Austria", Company, include_str!("at-geschaeftsbrief.tmplt")),
            Template::SkObchodnyList => ("sk-obchodny-list", "Obchodný list spoločnosti", "STN 01 6910 letter with the name, seat, IČO and register entry of § 3a.", "Slovakia", Company, include_str!("sk-obchodny-list.tmplt")),
            Template::CzObchodniDopis => ("cz-obchodni-dopis", "Obchodní dopis společnosti", "ČSN 01 6910 letter with the name, seat, IČO and register entry of § 435.", "Czechia", Company, include_str!("cz-obchodni-dopis.tmplt")),
            Template::UkCompanyLetter => ("uk-company-letter", "Company letter, UK", "Blocked letter with the registered name, number, office and part of the UK.", "United Kingdom", Company, include_str!("uk-company-letter.tmplt")),
        }
    }
}

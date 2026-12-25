use super::{
    params, Article, Columns, Error, Flavour, Limit, OptionalExtension, Person, Result, Rows,
    Store, Text,
};
use crate::cloud::convert::Signed;

impl Store {
    /// The people with a blog post, newest post first.
    pub(crate) fn bloggers(&self) -> Result<Vec<(String, i64, i64)>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT author, COUNT(*), MAX(published) FROM articles GROUP BY author ORDER BY MAX(published) DESC",
        )?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    pub(crate) fn articles(&self, author: &str, page: usize) -> Result<Vec<Article>> {
        let db = self.db();
        let mut stmt = db.prepare(&Columns::Article.select(
            "FROM articles WHERE author = ?1 ORDER BY published DESC, id DESC LIMIT ?2 OFFSET ?3",
        ))?;
        let rows = stmt
            .query_map(
                params![
                    author,
                    Limit::Page.size().signed(),
                    (page * Limit::Page.size()).signed()
                ],
                Rows::article_row,
            )?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    #[cfg(test)]
    pub(crate) fn article_count(&self, author: &str) -> Result<i64> {
        Ok(self.db().query_row(
            "SELECT COUNT(*) FROM articles WHERE author = ?1",
            [author],
            |r| r.get(0),
        )?)
    }

    pub(crate) fn article(&self, author: &str, slug: &str) -> Result<Article> {
        self.db()
            .query_row(
                &Columns::Article.select("FROM articles WHERE author = ?1 AND slug = ?2"),
                params![author, slug],
                Rows::article_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// Publishes a post on `who`'s own blog, or rewrites it when `slug`
    /// names one already there. Blog posts are MDX, as every LosOS page.
    pub(crate) fn publish(
        &self,
        who: &Person,
        slug: Option<&str>,
        title: &str,
        summary: &str,
        body: &str,
    ) -> Result<(Article, bool)> {
        let title = Text::title_ok(title)?;
        let body = Text::body_ok(body, Limit::Article.size())?;
        let summary = summary.trim();
        if summary.chars().count() > 500 || summary.chars().any(|c| c.is_control() && c != '\n') {
            return Err(Error::Invalid("a summary is at most 500 characters".into()));
        }
        let html = Text::render(body, Flavour::Mdx)?;
        let slug = match slug.filter(|s| !s.is_empty()) {
            Some(s) if Text::slug_ok(s) => s.to_string(),
            Some(_) => {
                return Err(Error::Invalid(
                    "an address is lowercase letters, digits and dashes".into(),
                ))
            }
            None => self.free_slug(&who.name, &Text::slugify(&title))?,
        };
        let at = Text::now();
        let fresh = {
            let db = self.db();
            let updated = db.execute(
                "UPDATE articles SET title = ?3, summary = ?4, body = ?5, html = ?6, updated = ?7
                 WHERE author = ?1 AND slug = ?2",
                params![who.name, slug, title, summary, body, html, at],
            )?;
            if updated == 0 {
                db.execute(
                    "INSERT INTO articles (author, slug, title, summary, body, html, published)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![who.name, slug, title, summary, body, html, at],
                )?;
            }
            updated == 0
        };
        Ok((self.article(&who.name, &slug)?, fresh))
    }

    pub(super) fn free_slug(&self, author: &str, base: &str) -> Result<String> {
        let db = self.db();
        for n in 1..1000 {
            let slug = if n == 1 {
                base.to_string()
            } else {
                format!("{base}-{n}")
            };
            let taken: Option<i64> = db
                .query_row(
                    "SELECT id FROM articles WHERE author = ?1 AND slug = ?2",
                    params![author, slug],
                    |r| r.get(0),
                )
                .optional()?;
            if taken.is_none() {
                return Ok(slug);
            }
        }
        Err(Error::Invalid("pick an address for this post".into()))
    }

    /// Takes a blog post down: its author's, or an administrator's.
    pub(crate) fn unpublish(&self, who: &Person, author: &str, slug: &str) -> Result<Article> {
        if author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        let a = self.article(author, slug)?;
        self.db()
            .execute("DELETE FROM articles WHERE id = ?1", [a.id])?;
        Ok(a)
    }

    // ── ActivityPub followers and deliveries ─────────────────────────────
}

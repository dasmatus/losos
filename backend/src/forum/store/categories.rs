use super::{params, Category, Error, Last, OptionalExtension, Person, Result, Store, Text};
use losos_forum_core::{rights::Rights, text::NewCategory};

impl Store {
    pub(crate) fn categories(&self) -> Result<Vec<Category>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT c.id, c.slug, c.name, c.description, c.kind, c.position,
                    (SELECT COUNT(*) FROM topics t WHERE t.category_id = c.id),
                    (SELECT COUNT(*) FROM posts p JOIN topics t ON p.topic_id = t.id WHERE t.category_id = c.id)
             FROM categories c WHERE c.hidden = 0 ORDER BY c.position, c.name",
        )?;
        let mut out: Vec<Category> = stmt
            .query_map([], |r| {
                Ok(Category::build()
                    .id(r.get(0)?)
                    .slug(r.get(1)?)
                    .name(r.get(2)?)
                    .description(r.get(3)?)
                    .kind(r.get(4)?)
                    .position(r.get(5)?)
                    .topics(r.get(6)?)
                    .posts(r.get(7)?)
                    .last(None)
                    .done())
            })?
            .collect::<losos_db::Result<_>>()?;
        let mut last = db.prepare(
            "SELECT t.id, t.title, p.author, p.created FROM posts p JOIN topics t ON p.topic_id = t.id
             WHERE t.category_id = ?1 ORDER BY p.id DESC LIMIT 1",
        )?;
        for c in &mut out {
            c.set_last(
                last.query_row([c.id()], |r| {
                    Ok(Last::build()
                        .topic(r.get(0)?)
                        .title(r.get(1)?)
                        .author(r.get(2)?)
                        .at(r.get(3)?)
                        .done())
                })
                .optional()?,
            );
        }
        Ok(out)
    }

    pub(crate) fn category(&self, slug: &str) -> Result<Category> {
        self.categories()?
            .into_iter()
            .find(|c| *c.slug() == slug)
            .ok_or(Error::NotFound)
    }

    /// A new category. Administrators only.
    pub(crate) fn add_category(
        &self,
        who: &Person,
        slug: &str,
        name: &str,
        description: &str,
        kind: &str,
    ) -> Result<Category> {
        Rights::administer(who)?;
        let new = NewCategory::check(slug, name, description, kind)?;
        {
            let db = self.db();
            let position: i64 = db.query_row(
                "SELECT COALESCE(MAX(position), 0) + 1 FROM categories",
                [],
                |r| r.get(0),
            )?;
            let done = db.execute(
                "INSERT INTO categories (slug, name, description, kind, position, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (slug) DO NOTHING",
                params![
                    slug,
                    new.name(),
                    new.description(),
                    kind,
                    position,
                    Text::now()
                ],
            )?;
            if done == 0 {
                return Err(Error::Invalid(format!(
                    "there is already a category {slug}"
                )));
            }
        }
        self.category(slug)
    }

    // ── topics ───────────────────────────────────────────────────────────
}

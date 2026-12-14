//! The box's index in an embedded Turso file: whose hives are here and
//! in what role, which boxes this one is paired with, and how many bytes
//! each person takes. The objects themselves are files ([`crate::files`]).

use std::path::Path;

use turso::{Builder, Connection, Value};

/// What this box is to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Their home box: the only one that keeps their hive for good.
    Home,
    /// A candidate the home box sent their data to while busy.
    Candidate,
}

impl Role {
    fn word(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Candidate => "candidate",
        }
    }
}

/// The open index.
pub struct Index {
    conn: Connection,
}

/// Why the index failed.
#[derive(Debug)]
pub struct IndexError(pub String);

impl From<turso::Error> for IndexError {
    fn from(e: turso::Error) -> Self {
        Self(e.to_string())
    }
}

impl Index {
    /// Open (or make) the index at `path`.
    ///
    /// # Errors
    /// Turso's, when the file cannot be opened or the tables made.
    pub async fn open(path: &Path) -> Result<Self, IndexError> {
        let path = path.to_str().ok_or_else(|| IndexError("path".into()))?;
        let db = Builder::new_local(path).build().await?;
        let conn = db.connect()?;
        for table in [
            "CREATE TABLE IF NOT EXISTS people (person TEXT PRIMARY KEY, role TEXT NOT NULL, head BLOB, home TEXT)",
            "CREATE TABLE IF NOT EXISTS peers (box TEXT PRIMARY KEY, public BLOB NOT NULL)",
            "CREATE TABLE IF NOT EXISTS usage (person TEXT PRIMARY KEY, bytes INTEGER NOT NULL)",
        ] {
            conn.execute(table, ()).await?;
        }
        Ok(Self { conn })
    }

    /// Record `person` here in `role`, with their latest `head`.
    ///
    /// # Errors
    /// Turso's.
    pub async fn set_person(
        &self,
        person: &str,
        role: Role,
        head: &[u8],
    ) -> Result<(), IndexError> {
        let sql = "INSERT INTO people (person, role, head) VALUES (?1, ?2, ?3) \
                   ON CONFLICT(person) DO UPDATE SET role = ?2, head = ?3";
        self.conn
            .execute(sql, (person, role.word(), head.to_vec()))
            .await?;
        Ok(())
    }

    /// The role and head of `person` here, if they are here.
    ///
    /// # Errors
    /// Turso's.
    pub async fn person(&self, person: &str) -> Result<Option<(Role, Vec<u8>)>, IndexError> {
        let mut rows = self
            .conn
            .query("SELECT role, head FROM people WHERE person = ?1", (person,))
            .await?;
        let Some(row) = rows.next().await? else {
            return Ok(None);
        };
        let role = match row.get_value(0)? {
            Value::Text(t) if t == "home" => Role::Home,
            _ => Role::Candidate,
        };
        let head = match row.get_value(1)? {
            Value::Blob(b) => b,
            _ => Vec::new(),
        };
        Ok(Some((role, head)))
    }

    /// Remember that `home` is the home box of `person`.
    ///
    /// # Errors
    /// Turso's.
    pub async fn set_home(&self, person: &str, home: &str) -> Result<(), IndexError> {
        self.conn
            .execute(
                "UPDATE people SET home = ?2 WHERE person = ?1",
                (person, home),
            )
            .await?;
        Ok(())
    }

    /// The home box of `person`, as their heads came from it.
    ///
    /// # Errors
    /// Turso's.
    pub async fn home_of(&self, person: &str) -> Result<Option<String>, IndexError> {
        let mut rows = self
            .conn
            .query("SELECT home FROM people WHERE person = ?1", (person,))
            .await?;
        Ok(match rows.next().await? {
            Some(row) => match row.get_value(0)? {
                Value::Text(t) => Some(t),
                _ => None,
            },
            None => None,
        })
    }

    /// Forget `person` here: the caller deletes their files.
    ///
    /// # Errors
    /// Turso's.
    pub async fn forget(&self, person: &str) -> Result<(), IndexError> {
        self.conn
            .execute("DELETE FROM people WHERE person = ?1", (person,))
            .await?;
        self.conn
            .execute("DELETE FROM usage WHERE person = ?1", (person,))
            .await?;
        Ok(())
    }

    /// Pin `public`, the hybrid key of the paired box `name`.
    ///
    /// # Errors
    /// Turso's.
    pub async fn pair(&self, name: &str, public: &[u8]) -> Result<(), IndexError> {
        let sql = "INSERT INTO peers (box, public) VALUES (?1, ?2) ON CONFLICT(box) DO UPDATE SET public = ?2";
        self.conn.execute(sql, (name, public.to_vec())).await?;
        Ok(())
    }

    /// The pinned key of the paired box `name`, if paired.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peer(&self, name: &str) -> Result<Option<Vec<u8>>, IndexError> {
        let mut rows = self
            .conn
            .query("SELECT public FROM peers WHERE box = ?1", (name,))
            .await?;
        Ok(match rows.next().await? {
            Some(row) => match row.get_value(0)? {
                Value::Blob(b) => Some(b),
                _ => None,
            },
            None => None,
        })
    }

    /// Every paired box and its pinned key.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peers(&self) -> Result<Vec<(String, Vec<u8>)>, IndexError> {
        let mut rows = self.conn.query("SELECT box, public FROM peers", ()).await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            if let (Value::Text(name), Value::Blob(public)) = (row.get_value(0)?, row.get_value(1)?)
            {
                out.push((name, public));
            }
        }
        Ok(out)
    }

    /// Count `bytes` more for `person`, for the lent storage quota.
    ///
    /// # Errors
    /// Turso's.
    pub async fn add_usage(&self, person: &str, bytes: i64) -> Result<(), IndexError> {
        let sql = "INSERT INTO usage (person, bytes) VALUES (?1, ?2) ON CONFLICT(person) DO UPDATE SET bytes = bytes + ?2";
        self.conn.execute(sql, (person, bytes)).await?;
        Ok(())
    }
}

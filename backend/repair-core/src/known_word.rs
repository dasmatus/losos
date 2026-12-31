//! Words that belong to programs, not to people.

/// Checks a word against what is known to be harmless.
pub(crate) struct KnownWord;

impl KnownWord {
    pub(crate) fn is_switch(value: &str) -> bool {
        Self::is_in(value, "true false yes no on off 1 0 none null")
    }

    pub(crate) fn is_common(value: &str) -> bool {
        Self::is_in(
            value,
            "postgres postgresql mysql mariadb sqlite sqlite3 redis valkey mongodb memcached \
             production development test debug info warn warning error trace verbose quiet \
             http https smtp smtps tls ssl starttls utf8 utf-8 utf8mb4 c.utf-8 en_us.utf-8 utc \
             root admin default local filesystem file memory disabled enabled auto always never \
             json text scram-sha-256 md5",
        )
    }

    /// The programs and orders that commands start with.
    pub(crate) fn is_verb(word: &str) -> bool {
        Self::is_in(
            word,
            "start serve server run web worker app main exec node npm python python3 java php \
             gunicorn uvicorn nginx apache2 httpd caddy postgres mysqld mariadbd redis-server \
             valkey-server mongod memcached minio wget curl pg_isready redis-cli healthcheck \
             migrate daemon standalone proxy api scheduler celery cmd cmd-shell",
        )
    }

    /// A folder every image has, or a socket or data folder of a program.
    pub(crate) fn is_system_path(path: &str) -> bool {
        let parts: usize = path.split('/').filter(|part| !part.is_empty()).count();
        let known = "/var/ /etc/ /run/ /usr/ /opt/ /tmp /app /data /config";
        parts <= 5
            && Self::is_plain_path(path)
            && known.split(' ').any(|start| path.starts_with(start))
            && (parts <= 1 || !(path.starts_with("/data/") || path.starts_with("/config/")))
    }

    pub(crate) fn is_plain_path(path: &str) -> bool {
        path.len() <= 96
            && path.starts_with('/')
            && path.chars().all(|letter| {
                letter.is_ascii_lowercase()
                    || letter.is_ascii_digit()
                    || matches!(letter, '/' | '.' | '_' | '-')
            })
    }

    fn is_in(word: &str, known: &str) -> bool {
        !word.is_empty()
            && known
                .split_whitespace()
                .any(|one| one.eq_ignore_ascii_case(word))
    }
}

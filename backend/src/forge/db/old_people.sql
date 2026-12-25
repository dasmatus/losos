-- What a box had from the first version of git.db on.
INSERT INTO users (id, login, lower_login, full_name, email, is_admin, created) VALUES
    (1, 'notshared', 'notshared', 'Juraj Sedliačik', 'juraj@teambox.local', 1, '2026-10-01T08:00:00Z'),
    (7, 'Eva', 'eva', 'Eva Lipková', '', 0, '2026-10-02T08:00:00Z');
INSERT INTO tokens (user_id, name, hash, last_eight, scopes, created)
    VALUES (1, 'laptop', 'aa11', '0badcafe', 'write:repository', '2026-10-01T08:00:00Z');
INSERT INTO repos (id, owner_id, name, lower_name, description, private, default_branch, created, updated) VALUES
    (3, 1, 'Salmon-Linux', 'salmon-linux', 'LosOS for office mini-PCs', 1, 'main', 'a', 'b'),
    (4, 1, 'salmon-linux.wiki', 'salmon-linux.wiki', '', 1, 'main', 'a', 'b');
INSERT INTO collaborators (repo_id, user_id, permission) VALUES (3, 7, 'write');

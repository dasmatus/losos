-- What it had once there were issues, from the second version on.
INSERT INTO issues (id, repo_id, number, poster_id, title, body, created, updated)
    VALUES (12, 3, 1, 7, 'Pick the kernel', 'Compare 6.18 LTS — čo je novšie?', 'a', 'b');
INSERT INTO issue_comments (issue_id, poster_id, body, created, updated)
    VALUES (12, 1, 'It boots all four lab machines.', 'a', 'b');

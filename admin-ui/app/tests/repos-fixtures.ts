/* The stand-in box behind tests/repos.browser.ts: its person, a
 * repository, a visitor from another box, a room and a pull request's
 * head, base and patch. */

export function fixtureHead(): string {
  return 'b'.repeat(40);
}

export function fixtureBase(): string {
  return 'a'.repeat(40);
}

export function fixtureMe() {
  return { id: 1, login: 'notshared', full_name: 'Matus', email: 'm@box', is_admin: true, is_bot: false };
}

/** LosOS Reviewer, and Jana whom CODEOWNERS names. */
export function fixtureReviewers() {
  const asked = { state: 'requested', previous: null, requested: true };
  return [
    { login: 'losos-reviewer', is_bot: true, code_owner: false, ...asked },
    { login: 'jana', is_bot: false, code_owner: true, ...asked },
  ];
}

/** A pull request as the list has it. */
export function fixtureListed(pull: object) {
  return { ...pull, labels: [], assignees: [], overview: null };
}

export function fixtureRepo() {
  return {
    id: 7,
    owner: { login: 'notshared' },
    name: 'notes',
    full_name: 'notshared/notes',
    description: 'Notes from the garden',
    private: true,
    visibility: 'private',
    default_branch: 'main',
    empty: false,
    fork: false,
    clone_url: 'https://mattbox.local/repos/notshared/notes.git',
    chat_via: 'mattbox.local',
    created: '2026-10-20T10:00:00Z',
    updated: '2026-10-21T09:00:00Z',
    permissions: { admin: true, push: true, pull: true },
  };
}

export function fixtureEva() {
  return {
    id: 9,
    login: 'eva@kitchenbox.local',
    full_name: 'Eva',
    email: '',
    is_admin: false,
    is_bot: false,
    matrix_id: '@eva:kitchenbox.local',
  };
}

export function fixtureRoom(): string {
  return '!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0';
}

export function fixturePatch(): string {
  return [
    '@@ -1,3 +1,4 @@',
    ' # Notes',
    '-Tomatoes in May.',
    '+Tomatoes in April.',
    '+Beans in May.',
    ' Water every evening.',
    '',
  ].join('\n');
}
